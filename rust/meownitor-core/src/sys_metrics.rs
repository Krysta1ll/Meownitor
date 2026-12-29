use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::catalog::{expand, Build, Catalog, Projects};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use serde::Serialize;

// MARK: - Native Darwin libproc bindings (zero `/bin/ps` subprocess overhead)

const PROC_PIDTASKALLINFO: libc::c_int = 2;
const PROC_PIDPATHINFO_MAXSIZE: usize = 4096;

#[repr(C)]
#[derive(Clone, Copy)]
struct ProcBsdInfo {
    pbi_flags: u32,
    pbi_status: u32,
    pbi_xstatus: u32,
    pbi_pid: u32,
    pbi_ppid: u32,
    pbi_uid: libc::uid_t,
    pbi_gid: libc::gid_t,
    pbi_ruid: libc::uid_t,
    pbi_rgid: libc::gid_t,
    pbi_svuid: libc::uid_t,
    pbi_svgid: libc::gid_t,
    rfu_1: u32,
    pbi_comm: [libc::c_char; 16],
    pbi_name: [libc::c_char; 32],
    pbi_nfiles: u32,
    pbi_pgid: u32,
    pbi_pjobc: u32,
    e_tdev: u32,
    e_tpgid: u32,
    pbi_nice: i32,
    pbi_start_tvsec: u64,
    pbi_start_tvusec: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ProcTaskInfo {
    pti_virtual_size: u64,
    pti_resident_size: u64,
    pti_total_user: u64,
    pti_total_system: u64,
    pti_threads_user: u64,
    pti_threads_system: u64,
    pti_policy: i32,
    pti_faults: i32,
    pti_pageins: i32,
    pti_cow_faults: i32,
    pti_messages_sent: i32,
    pti_messages_received: i32,
    pti_syscalls_mach: i32,
    pti_syscalls_unix: i32,
    pti_csw: i32,
    pti_threadnum: i32,
    pti_numrunning: i32,
    pti_priority: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ProcTaskAllInfo {
    pbsd: ProcBsdInfo,
    ptinfo: ProcTaskInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MachTimebaseInfo {
    numer: u32,
    denom: u32,
}

extern "C" {
    fn proc_listallpids(buffer: *mut libc::c_void, buffersize: libc::c_int) -> libc::c_int;
    fn proc_pidinfo(
        pid: libc::c_int,
        flavor: libc::c_int,
        arg: u64,
        buffer: *mut libc::c_void,
        buffersize: libc::c_int,
    ) -> libc::c_int;
    fn proc_pidpath(
        pid: libc::c_int,
        buffer: *mut libc::c_void,
        buffersize: u32,
    ) -> libc::c_int;
    fn mach_timebase_info(info: *mut MachTimebaseInfo) -> libc::c_int;
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeProcessEntry {
    pub id: i32,
    pub name: String,
    pub path: String,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
}

struct PrevProcCpu {
    last_sample: Instant,
    ticks_by_pid: HashMap<i32, u64>,
    ns_per_tick: f64,
}

static PREV_PROC_CPU: OnceLock<Mutex<PrevProcCpu>> = OnceLock::new();

fn mach_ns_per_tick() -> f64 {
    let mut tb = MachTimebaseInfo { numer: 1, denom: 1 };
    unsafe {
        mach_timebase_info(&mut tb);
    }
    if tb.denom == 0 {
        1.0
    } else {
        tb.numer as f64 / tb.denom as f64
    }
}

/// Collects running macOS processes purely in-process using Darwin `libproc` (<1ms, zero subprocesses).
pub fn collect_processes_native() -> Vec<NativeProcessEntry> {
    let state_lock = PREV_PROC_CPU.get_or_init(|| {
        Mutex::new(PrevProcCpu {
            last_sample: Instant::now(),
            ticks_by_pid: HashMap::with_capacity(512),
            ns_per_tick: mach_ns_per_tick(),
        })
    });

    let count_hint = unsafe { proc_listallpids(std::ptr::null_mut(), 0) };
    if count_hint <= 0 {
        return Vec::new();
    }
    let cap = (count_hint as usize) + 64;
    let mut pids: Vec<libc::c_int> = vec![0; cap];
    let bytes = (cap * std::mem::size_of::<libc::c_int>()) as libc::c_int;
    let filled = unsafe { proc_listallpids(pids.as_mut_ptr() as *mut libc::c_void, bytes) };
    if filled <= 0 {
        return Vec::new();
    }
    pids.truncate((filled as usize).min(cap));

    let now = Instant::now();
    let mut guard = match state_lock.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    let dt_ns = now.duration_since(guard.last_sample).as_nanos() as f64;
    let ns_per_tick = guard.ns_per_tick;
    let has_prev = !guard.ticks_by_pid.is_empty() && dt_ns > 50_000_000.0;

    let mut next_ticks = HashMap::with_capacity(pids.len());
    let mut results = Vec::with_capacity(pids.len());
    let mut path_buf = [0u8; PROC_PIDPATHINFO_MAXSIZE];

    for pid in pids {
        if pid <= 0 {
            continue;
        }
        let mut info = unsafe { std::mem::zeroed::<ProcTaskAllInfo>() };
        let ret = unsafe {
            proc_pidinfo(
                pid,
                PROC_PIDTASKALLINFO,
                0,
                (&mut info as *mut ProcTaskAllInfo) as *mut libc::c_void,
                std::mem::size_of::<ProcTaskAllInfo>() as libc::c_int,
            )
        };
        if ret != std::mem::size_of::<ProcTaskAllInfo>() as libc::c_int {
            continue;
        }

        let total_ticks = info
            .ptinfo
            .pti_total_user
            .saturating_add(info.ptinfo.pti_total_system);
        next_ticks.insert(pid, total_ticks);

        let cpu_pct = if has_prev {
            if let Some(&prev) = guard.ticks_by_pid.get(&pid) {
                if total_ticks >= prev {
                    let delta_ns = (total_ticks - prev) as f64 * ns_per_tick;
                    ((delta_ns / dt_ns) * 100.0).clamp(0.0, 2400.0)
                } else {
                    0.0
                }
            } else {
                0.0
            }
        } else {
            0.0
        };

        let path_len = unsafe {
            proc_pidpath(
                pid,
                path_buf.as_mut_ptr() as *mut libc::c_void,
                PROC_PIDPATHINFO_MAXSIZE as u32,
            )
        };
        let path = if path_len > 0 {
            String::from_utf8_lossy(&path_buf[..path_len as usize]).into_owned()
        } else {
            String::new()
        };

        let name = if !path.is_empty() {
            Path::new(&path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string()
        } else {
            c_char_slice_to_string(&info.pbsd.pbi_name)
                .filter(|s| !s.is_empty())
                .or_else(|| c_char_slice_to_string(&info.pbsd.pbi_comm))
                .unwrap_or_else(|| format!("pid-{pid}"))
        };

        if name.is_empty() {
            continue;
        }

        results.push(NativeProcessEntry {
            id: pid,
            name,
            path: if path.is_empty() { String::new() } else { path },
            cpu_percent: (cpu_pct * 10.0).round() / 10.0,
            memory_bytes: info.ptinfo.pti_resident_size,
        });
    }

    guard.last_sample = now;
    guard.ticks_by_pid = next_ticks;
    results
}

fn c_char_slice_to_string(buf: &[libc::c_char]) -> Option<String> {
    let bytes: &[u8] = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, buf.len()) };
    let nul = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    if nul == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes[..nul]).into_owned())
}

// What fills the disk

#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub title: String,
    pub path: String,
    /// One of the catalog's kinds.
    pub kind: String,
    /// Not safe to throw out unseen.
    pub look: bool,
}

/// Every place of the catalog that is there, and every build folder in its projects. How large they are is measured one by one
/// afterwards, for that takes long.
pub fn find_catalog(home: &str, catalog: &Catalog) -> Vec<Found> {
    let mut all: Vec<Found> = catalog.places.iter().flat_map(|p| expand(home, &p.path).into_iter().map(move |path| (p, path)))
        .map(|(p, path)| Found { title: p.title(&path), path: path.to_string_lossy().into_owned(), kind: p.kind.clone(), look: p.look }).collect();
    let mut seen = HashSet::new();
    for root in catalog.projects.roots.iter().flat_map(|r| expand(home, r)) {
        let mut found = Vec::new();
        find_builds(&catalog.projects, &root, 1, &mut found);
        for (path, build, look) in found.into_iter().filter(|f| seen.insert(f.0.clone())) {
            // known by its project, not by the folder that is called the same in all of them
            let title = path.parent().and_then(Path::file_name).unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
            all.push(Found { title, path: path.to_string_lossy().into_owned(), kind: build.kind.clone(), look });
        }
    }
    all
}

fn find_builds<'a>(rule: &'a Projects, dir: &Path, depth: usize, out: &mut Vec<(PathBuf, &'a Build, bool)>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if rule.skip.contains(&name) || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let path = entry.path();
        if let Some(build) = rule.builds.iter().find(|b| b.folder == name) {
            let made = build.beside.iter().any(|f| dir.join(f).exists());
            if made || !build.only {
                // something in it that is not made by a build: to be looked at first
                let own = !build.unless.is_empty()
                    && fs::read_dir(&path).is_ok_and(|rd| rd.flatten().any(|e| {
                        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                        build.unless.iter().any(|u| if u.starts_with('.') { name.ends_with(u.as_str()) } else { name.contains(u.as_str()) })
                    }));
                out.push((path, build, own || !made));
                continue;
            }
        }
        if depth < rule.deep && (!name.starts_with('.') || rule.enter.contains(&name)) {
            find_builds(rule, &path, depth + 1, out);
        }
    }
}

/// Computes real APFS on-disk allocated bytes using iterative stack + `st_blocks * 512`,
/// deduplicating hardlinks via `(st_dev, st_ino)` and never following symlinks.
pub fn dir_allocated_bytes(root: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(path) = stack.pop() {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_file() {
            if meta.nlink() > 1 && !seen_inodes.insert((meta.dev(), meta.ino())) {
                continue;
            }
            total = total.saturating_add(meta.blocks().saturating_mul(512));
        } else if meta.is_dir() {
            if let Ok(rd) = fs::read_dir(&path) {
                for entry in rd.flatten() {
                    stack.push(entry.path());
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_process_collector_finds_current_process() {
        let list = collect_processes_native();
        let my_pid = std::process::id() as i32;
        assert!(list.iter().any(|p| p.id == my_pid));
    }

    #[test]
    fn native_dir_size_counts_real_bytes() {
        let tmp = std::env::temp_dir().join(format!("meownitor_rs_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("a.bin"), vec![1u8; 8192]).unwrap();
        let sz = dir_allocated_bytes(&tmp);
        let _ = fs::remove_dir_all(&tmp);
        assert!(sz >= 4096);
    }
}
