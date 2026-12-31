//! What can be cleaned away: what the catalog names, and what is found by itself. The caches of programs, the caches that a browser
//! inside a program keeps, old logs, installers, builds, and what programs left behind that are gone. Nothing here removes anything;
//! `may_go` is asked again for every path before it does go.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::catalog::{expand, Build, Catalog, Place, Projects};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Installed {
    pub id: String,
    pub name: String,
    /// What else it is called: its folders often go by the name of its bundle.
    #[serde(default)]
    pub also: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Found {
    pub title: String,
    /// What is shown of it, and all that belongs to it.
    pub path: String,
    pub paths: Vec<String>,
    /// One of the catalog's kinds.
    pub kind: String,
    /// Not safe to throw out unseen.
    pub look: bool,
    /// Only when the person says so.
    pub ask: bool,
    /// Proposed only when it has been left alone for so many days.
    pub days: u32,
    pub after: String,
    /// The program it belongs to, as far as that is known.
    pub owner: String,
    /// Under the name of a program that was not found: that is to be made sure of.
    pub left: bool,
}

fn text(p: &Path) -> String { p.to_string_lossy().into_owned() }
fn last(p: &Path) -> String { p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()) }

/// The folders in `dir`, no links and nothing hidden, by name.
fn folders(dir: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && !e.file_name().to_string_lossy().starts_with('.')).map(|e| e.path()).collect();
    all.sort();
    all
}

/// Everything there is to show. How large it is is measured one by one afterwards, for that takes long.
#[must_use]
pub fn find(home: &str, catalog: &Catalog, apps: &[Installed]) -> Vec<Found> {
    let mut all: Vec<Found> = Vec::new();
    for p in &catalog.places {
        for path in expand(home, &p.path) {
            let look = p.look || keeps(catalog, &path);
            all.push(Found { title: p.title(&path), paths: vec![text(&path)], path: text(&path), kind: p.kind.clone(), look, ask: p.ask, after: p.after.clone(), owner: p.owner.clone(), ..Found::default() });
        }
    }
    let named: Vec<PathBuf> = all.iter().map(|f| PathBuf::from(&f.path)).collect();
    all.extend(caches(home, catalog, apps, &named));
    all.extend(browsers_within(home, catalog, apps));
    all.extend(orphans(home, catalog, apps, &named));
    all.extend(old(home, catalog, SystemTime::now()));
    let mut seen = HashSet::new();
    for root in catalog.projects.roots.iter().flat_map(|r| expand(home, r)) {
        let mut found = Vec::new();
        find_builds(&catalog.projects, &root, 1, &mut found);
        for (path, build, look) in found.into_iter().filter(|f| seen.insert(f.0.clone())) {
            // known by its project, not by the folder that is called the same in all of them
            let title = path.parent().map_or_else(|| last(&path), last);
            all.push(Found { title, paths: vec![text(&path)], path: text(&path), kind: build.kind.clone(), look, days: build.days, after: if look { UNSURE.into() } else { build.after.clone() }, ..Found::default() });
        }
    }
    joined(all)
}

/// What belongs to the same program and is of the same kind is one thing, wherever it lies.
fn joined(all: Vec<Found>) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    for f in all {
        let same = |o: &&mut Found| !f.owner.is_empty() && matches!(f.kind.as_str(), "cache" | "web") && (&o.owner, &o.kind, o.look, o.ask) == (&f.owner, &f.kind, f.look, f.ask);
        match out.iter_mut().find(same) {
            Some(o) => o.paths.extend(f.paths),
            None => out.push(f),
        }
    }
    out
}

fn is_never(catalog: &Catalog, name: &str) -> bool {
    let name = name.to_lowercase();
    catalog.never.iter().any(|n| name.contains(n.as_str()))
}

fn keeps(catalog: &Catalog, path: &Path) -> bool { catalog.keeps.iter().any(|k| path.join(k).exists()) }

/// `com.maker.Program`, with what a file adds to it taken off. Names of one or two parts are too little to go by.
fn identifier(name: &str) -> Option<&str> {
    let id = [".plist", ".savedState", ".binarycookies"].iter().find_map(|e| name.strip_suffix(e)).unwrap_or(name);
    let mut parts = id.split('.');
    let first = parts.next().unwrap_or("");
    let fine = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == ' ');
    ((2..=8).contains(&first.len()) && first.chars().all(|c| c.is_ascii_lowercase()) && id.split('.').count() >= 3 && id.split('.').all(fine)).then_some(id)
}

/// The program something is named after: by its identifier, also with more behind it (`com.maker.Program.helper`), or by its name.
fn owner<'a>(name: &str, apps: &'a [Installed]) -> Option<&'a Installed> {
    let name = name.to_lowercase();
    apps.iter().filter(|a| !a.id.is_empty()).filter(|a| { let id = a.id.to_lowercase(); name == id || name.strip_prefix(&id).is_some_and(|r| r.starts_with('.')) }).max_by_key(|a| a.id.len())
        .or_else(|| apps.iter().find(|a| a.name.to_lowercase() == name || a.also.iter().any(|n| n.to_lowercase() == name)))
}

/// Whether the same maker still has a program here. What several of its programs share is no leftover of one.
fn maker_is_here(id: &str, apps: &[Installed]) -> bool {
    let maker = |id: &str| id.to_lowercase().splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
    let m = maker(id);
    apps.iter().any(|a| maker(&a.id) == m)
}

const SLOWER: &str = "下次打開會慢一點，之後就正常";
const UNSURE: &str = "不能確定裡面全是編譯做出來的，要自己打開來看";
const UNKNOWN: &str = "認不出是誰的快取。多半會自己再長出來";

fn kind_of(catalog: &Catalog, owner: &str) -> String { if catalog.browsers.iter().any(|b| b.eq_ignore_ascii_case(owner)) { "web".into() } else { "cache".into() } }

fn caches(home: &str, catalog: &Catalog, apps: &[Installed], named: &[PathBuf]) -> Vec<Found> {
    let mut out = Vec::new();
    let mut waiting = folders(&PathBuf::from(home).join("Library/Caches"));
    waiting.reverse();
    while let Some(path) = waiting.pop() {
        if named.iter().any(|n| path.starts_with(n)) { continue; }
        let name = last(&path);
        if is_never(catalog, &name) { continue; }
        // the catalog knows a part of it: the other parts by themselves
        if named.iter().any(|n| n.starts_with(&path)) { waiting.extend(folders(&path).into_iter().rev()); continue; }
        let mut f = Found { title: name.clone(), paths: vec![text(&path)], path: text(&path), kind: "cache".into(), look: keeps(catalog, &path), ..Found::default() };
        if f.look {
            f.after = "裡面有編輯的歷史紀錄，不能當快取丟".into();
        } else if let Some(a) = owner(&name, apps) {
            (f.title, f.owner, f.after, f.kind) = (a.name.clone(), a.id.clone(), SLOWER.into(), kind_of(catalog, &a.id));
        } else {
            // one that is named like a program and has none stands with what is left behind
            if identifier(&name).is_some_and(|id| !maker_is_here(id, apps)) { continue; }
            (f.ask, f.after) = (true, UNKNOWN.into());
        }
        out.push(f);
    }
    out
}

/// What the browser inside a program makes again by itself. Its other folders hold what the person has done there.
const WITHIN: [&str; 9] = ["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnGraphiteCache", "DawnWebGPUCache", "GraphiteDawnCache", "GrShaderCache", "ShaderCache"];

fn browsers_within(home: &str, catalog: &Catalog, apps: &[Installed]) -> Vec<Found> {
    fn look(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let here: Vec<PathBuf> = folders(dir);
        let made: Vec<PathBuf> = here.iter().filter(|p| WITHIN.contains(&last(p).as_str())).cloned().collect();
        // one alone may be anybody's folder that is called so
        if made.len() >= 2 { out.extend(made); }
        if depth > 0 { for d in here.iter().filter(|p| !WITHIN.contains(&last(p).as_str())) { look(d, depth - 1, out); } }
    }
    let base = PathBuf::from(home).join("Library/Application Support");
    let mut out = Vec::new();
    for top in folders(&base) {
        if is_never(catalog, &last(&top)) { continue; }
        let mut all = Vec::new();
        look(&top, 3, &mut all);
        // `Google/Chrome/Default`: the maker's folder is no program
        let mut by: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
        for p in all {
            let inner: Vec<_> = p.strip_prefix(&top).unwrap_or(&p).components().collect();
            let own = if WITHIN.iter().any(|w| top.join(w).is_dir()) || inner.len() < 2 { top.clone() } else { top.join(inner[0]) };
            by.entry(own).or_default().push(p);
        }
        for (dir, paths) in by {
            let name = last(&dir);
            let full = dir.strip_prefix(&base).map(|p| text(p).replace('/', " ")).unwrap_or_default();
            let a = owner(&name, apps).or_else(|| owner(&full, apps));
            out.push(Found {
                title: a.map_or(name, |a| a.name.clone()), path: text(&dir), paths: paths.iter().map(|p| text(p)).collect(),
                kind: a.map_or("cache".into(), |a| kind_of(catalog, &a.id)), after: if a.is_some() { SLOWER } else { UNKNOWN }.into(), ask: a.is_none(), owner: a.map_or(String::new(), |a| a.id.clone()), ..Found::default()
            });
        }
    }
    out
}

/// What stands under the identifier of a program that is not here, nor any other of the same maker. It is never proposed.
fn orphans(home: &str, catalog: &Catalog, apps: &[Installed], named: &[PathBuf]) -> Vec<Found> {
    let mut by: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for place in catalog.leftovers.iter().filter(|p: &&Place| p.orphans) {
        for dir in expand(home, &place.path) {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if e.file_type().is_ok_and(|t| t.is_symlink()) || is_never(catalog, &name) || named.contains(&e.path()) { continue; }
                let Some(id) = identifier(&name) else { continue };
                if owner(id, apps).is_none() && !maker_is_here(id, apps) { by.entry(id.to_owned()).or_default().push(e.path()); }
            }
        }
    }
    by.into_iter().map(|(id, mut paths)| {
        paths.sort();
        Found { title: id.split_once('.').map_or(id.as_str(), |(_, rest)| rest).to_owned(), path: text(&paths[0]), paths: paths.iter().map(|p| text(p)).collect(), kind: "left".into(), ask: true, after: "找不到這個程式了。裡面可能有你的設定和資料".into(), owner: id, left: true, ..Found::default() }
    }).collect()
}

fn old(home: &str, catalog: &Catalog, now: SystemTime) -> Vec<Found> {
    let mut out = Vec::new();
    for rule in &catalog.old {
        for dir in expand(home, &rule.path) {
            let before = now - Duration::from_secs(u64::from(rule.days) * 86_400);
            let mut paths: Vec<PathBuf> = fs::read_dir(&dir).into_iter().flatten().flatten().filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let known = rule.ends.is_empty() || name.rsplit_once('.').is_some_and(|(_, end)| rule.ends.iter().any(|r| r.eq_ignore_ascii_case(end)));
                known && !name.starts_with('.') && !e.file_type().map_or(true, |t| t.is_symlink())
                    // a folder that has a rule of its own
                    && !catalog.old.iter().any(|o| o.path != rule.path && expand(home, &o.path).contains(&e.path()))
            }).map(|e| e.path()).filter(|p| measure(&[p], &[]).newest.is_some_and(|t| t < before)).collect();
            paths.sort();
            let one = |title: String, path: &Path, paths: Vec<String>| Found { title, path: text(path), paths, kind: rule.kind.clone(), ask: rule.ask, after: rule.after.clone(), ..Found::default() };
            if rule.name.is_empty() { out.extend(paths.iter().map(|p| one(last(p), p, vec![text(p)]))); } else if !paths.is_empty() { out.push(one(rule.name.clone(), &dir, paths.iter().map(|p| text(p)).collect())); }
        }
    }
    out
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

// How large

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Measured {
    /// How much more room there would be without it.
    pub bytes: u64,
    /// When a file in it was last written.
    pub newest: Option<SystemTime>,
}

impl Measured {
    #[must_use]
    pub fn newest_secs(&self) -> f64 { self.newest.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64()) }
}

/// What a file shares with others. On APFS a copy takes no room of its own until one of the two is written to.
struct Shared {
    /// What is in this file alone.
    own: u64,
    /// The same for all that are still copies of each other, and how many there are.
    family: u64,
    members: u32,
}

const PRIVATE_SIZE: u32 = 0x0008;
const CLONE_ID: u32 = 0x0100;
const CLONE_COUNT: u32 = 0x1000;
const EXTENDED: u32 = 0x20;

/// Nothing where the file system does not know of such things.
fn shared(path: &Path) -> Option<Shared> {
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut want = libc::attrlist { bitmapcount: libc::ATTR_BIT_MAP_COUNT, reserved: 0, commonattr: libc::ATTR_CMN_RETURNED_ATTRS, volattr: 0, dirattr: 0, fileattr: 0, forkattr: PRIVATE_SIZE | CLONE_ID | CLONE_COUNT };
    // the length, five sets of what is there, then the three in the order of their bits
    let mut b = [0_u32; 11];
    // SAFETY: the buffer is as long as is said, and nothing else is written.
    let failed = unsafe { libc::getattrlist(c.as_ptr(), (&raw mut want).cast(), b.as_mut_ptr().cast(), 44, libc::FSOPT_NOFOLLOW | EXTENDED) };
    if failed != 0 || b[0] != 44 || b[5] != want.forkattr { return None; }
    let long = |i: usize| u64::from(b[i]) | u64::from(b[i + 1]) << 32;
    Some(Shared { own: long(6), family: long(8), members: b[10] })
}

/// How much room there would be more without them: a file with several names, or one that shares its room with copies of it, counts
/// only when all of these are in here. Links are never followed, and what is in `except` belongs to somebody else.
pub fn measure<P: AsRef<Path>>(roots: &[P], except: &[String]) -> Measured {
    let mut m = Measured::default();
    let mut names: HashMap<(u64, u64), (u64, u64)> = HashMap::new();
    let mut families: HashMap<(u64, u64), (u32, u32, u64, u64)> = HashMap::new();
    let except: HashSet<&Path> = except.iter().map(Path::new).collect();
    let mut stack: Vec<PathBuf> = roots.iter().map(|p| p.as_ref().to_path_buf()).collect();
    while let Some(path) = stack.pop() {
        if !except.is_empty() && except.contains(path.as_path()) { continue; }
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if meta.is_dir() {
            if let Ok(rd) = fs::read_dir(&path) { stack.extend(rd.flatten().map(|e| e.path())); }
            continue;
        }
        if !meta.is_file() { continue; }
        m.newest = m.newest.max(meta.modified().ok());
        let room = meta.blocks().saturating_mul(512);
        if room == 0 { continue; }
        if meta.nlink() > 1 {
            let (seen, _) = names.entry((meta.dev(), meta.ino())).or_insert((0, room));
            *seen += 1;
            if *seen < meta.nlink() { continue; }
        }
        match shared(&path) {
            Some(s) if s.members > 1 => {
                let f = families.entry((meta.dev(), s.family)).or_insert((0, s.members, room, 0));
                f.0 += 1;
                f.3 += s.own;
            }
            Some(s) => m.bytes = m.bytes.saturating_add(s.own.min(room)),
            None => m.bytes = m.bytes.saturating_add(room),
        }
    }
    m.bytes = m.bytes.saturating_add(families.values().map(|&(seen, all, room, own)| if seen >= all { room } else { own }).sum());
    m
}

// Whether it may go

/// Folders of the home that are the person's or the system's as a whole, whatever a list says.
const WHOLE: [&str; 12] = ["Applications", "Desktop", "Documents", "Downloads", "Library", "Movies", "Music", "Pictures", "Public", ".ssh", ".gnupg", ".Trash"];

/// Why this must not go, if there is a reason. It is asked right before it goes, whoever proposed it.
#[must_use]
pub fn may_not_go(home: &str, catalog: &Catalog, path: &str) -> Option<String> {
    let p = Path::new(path);
    if !p.is_absolute() || path.contains('\0') || p.components().any(|c| matches!(c, Component::ParentDir)) || path.contains("/./") { return Some("路徑不對".into()); }
    let as_said = p.strip_prefix(home).ok();
    let (Ok(home), Ok(real)) = (fs::canonicalize(home), fs::canonicalize(p)) else { return Some("已經不在了".into()) };
    let Ok(meta) = fs::symlink_metadata(p) else { return Some("已經不在了".into()) };
    // by a link one would come to something else than what was shown
    let straight = as_said.map_or_else(|| p.to_path_buf(), |rest| home.join(rest));
    if meta.file_type().is_symlink() || straight != real { return Some("這是連到別處的捷徑".into()); }
    let Ok(inner) = real.strip_prefix(&home) else { return Some("不在你的個人資料夾裡".into()) };
    let parts: Vec<String> = inner.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    let whole = match parts.as_slice() {
        [] => true,
        [a] => WHOLE.iter().any(|w| w.eq_ignore_ascii_case(a)) || meta.is_dir(),
        [a, _] => a.eq_ignore_ascii_case("Library"),
        _ => false,
    };
    if whole { return Some("這是整個系統資料夾".into()); }
    if meta.uid() != unsafe { libc::geteuid() } { return Some("不是你的檔案".into()); }
    if p.parent().and_then(|d| fs::symlink_metadata(d).ok()).is_none_or(|d| d.dev() != meta.dev()) { return Some("這是另一個磁碟".into()); }
    if real.join(".git").exists() { return Some("裡面是一個 Git 倉庫".into()); }
    let locked = catalog.places.iter().filter(|c| c.look).flat_map(|c| expand(&text(&home), &c.path)).any(|l| l.starts_with(&real));
    locked.then(|| "裡面有要你自己決定的東西".into())
}

// Who is at it

const LIST_FILES: libc::c_int = 1;
const FOLDERS: libc::c_int = 9;
const FILE_WITH_PATH: libc::c_int = 2;
const IS_FILE: u32 = 1;
/// `vnode_info_path`: what is known of the file, then its path.
const PATH_AT: usize = 152;
const PATH_LONG: usize = 1024;

extern "C" {
    fn proc_pidfdinfo(pid: libc::c_int, fd: libc::c_int, flavor: libc::c_int, buffer: *mut libc::c_void, size: libc::c_int) -> libc::c_int;
}

fn path_in(buf: &[u8], at: usize) -> Option<&str> {
    let bytes = buf.get(at..at + PATH_LONG)?;
    std::str::from_utf8(&bytes[..bytes.iter().position(|b| *b == 0)?]).ok().filter(|p| !p.is_empty())
}

/// For every one of `paths`, a program that has something in it open or works in it. Only the person's own programs can be asked.
#[must_use]
pub fn holders(paths: &[String]) -> Vec<Option<String>> {
    let mut out: Vec<Option<String>> = vec![None; paths.len()];
    let wanted: Vec<PathBuf> = paths.iter().map(|p| fs::canonicalize(p).unwrap_or_else(|_| p.into())).collect();
    let me = std::process::id() as i32;
    let mut pids = vec![0_i32; 16_384];
    // SAFETY: each call is given a buffer and how long it is, and says how much of it was filled.
    let n = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), (pids.len() * 4) as i32) };
    let mut files = vec![[0_u32; 2]; 65_536];
    for &pid in pids.iter().take(n.max(0) as usize).filter(|p| **p > 0 && **p != me) {
        let mut hit = |path: &str| {
            for (w, o) in wanted.iter().zip(&mut out) {
                if o.is_none() && Path::new(path).starts_with(w) {
                    let mut name = [0_u8; 256];
                    let k = unsafe { libc::proc_name(pid, name.as_mut_ptr().cast(), 256) };
                    *o = Some(String::from_utf8_lossy(&name[..k.max(0) as usize]).into_owned());
                }
            }
        };
        let mut two = [0_u8; 2 * (PATH_AT + PATH_LONG)];
        if unsafe { libc::proc_pidinfo(pid, FOLDERS, 0, two.as_mut_ptr().cast(), two.len() as i32) } as usize == two.len() {
            if let Some(p) = path_in(&two, PATH_AT) { hit(p); }
        }
        let got = unsafe { libc::proc_pidinfo(pid, LIST_FILES, 0, files.as_mut_ptr().cast(), (files.len() * 8) as i32) };
        for &[fd, _] in files.iter().take(got.max(0) as usize / 8).filter(|f| f[1] == IS_FILE) {
            // 24 bytes about how it is open come first
            let mut one = [0_u8; 24 + PATH_AT + PATH_LONG];
            if unsafe { proc_pidfdinfo(pid, fd as i32, FILE_WITH_PATH, one.as_mut_ptr().cast(), one.len() as i32) } as usize == one.len() {
                if let Some(p) = path_in(&one, 24 + PATH_AT) { hit(p); }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::load;

    struct Home(PathBuf);
    impl Home {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("meownitor-junk-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(fs::canonicalize(p).unwrap())
        }
        fn put(&self, p: &str, days: u64) -> PathBuf {
            let p = self.0.join(p);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, [1_u8; 5000]).unwrap();
            fs::File::options().write(true).open(&p).unwrap().set_modified(SystemTime::now() - Duration::from_secs(days * 86_400)).unwrap();
            p
        }
        fn at(&self) -> &str { self.0.to_str().unwrap() }
    }
    impl Drop for Home { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    fn apps() -> Vec<Installed> { [("com.google.Chrome", "Google Chrome"), ("com.maker.Paint", "Paint"), ("com.tinyspeck.slackmacgap", "Slack")].map(|(id, name)| Installed { id: id.into(), name: name.into(), also: vec![format!("{name} Beta")] }).into() }

    #[test]
    fn caches_are_known_by_their_program() {
        let h = Home::new("caches");
        for p in ["com.maker.Paint/a", "com.maker.Paint.updater/a", "Google/Chrome/a", "Google/AndroidStudio2026.2/LocalHistory/a", "com.apple.Music/a", "SomeVPN/a", "colima/a", "com.gone.Thing/a", "com.maker.Other/a"] { h.put(&format!("Library/Caches/{p}"), 0); }
        for p in ["Slack/Cache/a", "Slack/Code Cache/a", "Slack/Local Storage/a", "Google/Chrome/Default/Code Cache/a", "Google/Chrome/Default/GPUCache/a", "Google/Chrome/Default/History", "Notes/Cache/a"] { h.put(&format!("Library/Application Support/{p}"), 0); }
        let all = find(h.at(), &load(Path::new("")).unwrap(), &apps());
        let of = |title: &str| all.iter().find(|f| f.title == title).unwrap_or_else(|| panic!("no {title}"));
        assert_eq!(of("Paint").paths.len(), 2);
        assert!(!of("Paint").ask && of("Paint").owner == "com.maker.Paint");
        assert_eq!((of("Google Chrome").kind.as_str(), of("Google Chrome").paths.len()), ("web", 3));
        assert_eq!(of("Slack").paths.len(), 2, "what was written there stays");
        assert!(of("AndroidStudio2026.2").look, "it keeps the history of what was edited");
        assert!(of("colima").ask);
        assert!(of("com.maker.Other").ask, "a maker that is here: not left behind, but not known either");
        assert!(of("gone.Thing").left && of("gone.Thing").ask);
        for no in ["com.apple.Music", "SomeVPN", "Notes", "Google"] { assert!(!all.iter().any(|f| f.title == no), "{no}"); }
        assert!(!all.iter().flat_map(|f| &f.paths).any(|p| p.contains("History") && !p.contains("AndroidStudio") || p.contains("Local Storage")));
    }

    #[test]
    fn what_a_program_left_is_gathered() {
        let h = Home::new("orphans");
        for p in ["Application Support/com.gone.Thing/a", "Preferences/com.gone.Thing.plist", "Caches/com.gone.Thing/a", "Preferences/com.maker.Old.plist", "Preferences/com.apple.dock.plist", "Application Support/Thing/a", "Containers/com.gone.Thing/a", "LaunchAgents/com.gone.Thing.plist"] { h.put(&format!("Library/{p}"), 0); }
        let all = find(h.at(), &load(Path::new("")).unwrap(), &apps());
        let left: Vec<_> = all.iter().filter(|f| f.left).collect();
        assert_eq!(left.len(), 1);
        assert_eq!((left[0].title.as_str(), left[0].owner.as_str(), left[0].paths.len()), ("gone.Thing", "com.gone.Thing", 3));
        assert!(identifier("Thing").is_none() && identifier("maker.Thing").is_none() && identifier("1.2.3").is_none());
    }

    #[test]
    fn only_what_is_old_enough() {
        let h = Home::new("old");
        h.put("Library/Logs/new.log", 1); h.put("Library/Logs/old.log", 40); h.put("Library/Logs/App/a", 40); h.put("Library/Logs/App/b", 1);
        h.put("Library/Logs/DiagnosticReports/a.ips", 20); h.put("Library/Logs/DiagnosticReports/b.ips", 40);
        h.put("Downloads/Tool.DMG", 40); h.put("Downloads/New.dmg", 1); h.put("Downloads/letter.pdf", 400); h.put("Downloads/film.mp4.part", 40);
        let all = find(h.at(), &load(Path::new("")).unwrap(), &[]);
        let paths = |t: &str| all.iter().find(|f| f.title == t).map(|f| f.paths.iter().map(|p| last(Path::new(p))).collect::<Vec<_>>());
        assert_eq!(paths("舊紀錄"), Some(vec!["old.log".into()]));
        assert_eq!(paths("當機報告"), Some(vec!["b.ips".into()]));
        assert_eq!(paths("Tool.DMG"), Some(vec!["Tool.DMG".into()]));
        assert_eq!(paths("沒下載完的"), Some(vec!["film.mp4.part".into()]));
        assert!(paths("New.dmg").is_none() && paths("letter.pdf").is_none());
    }

    #[test]
    fn some_things_never_go() {
        let h = Home::new("never");
        let catalog = load(Path::new("")).unwrap();
        let ok = h.put("Library/Caches/x/a", 0);
        h.put("Work/shop/.git/HEAD", 0); h.put("Library/Developer/Xcode/Archives/a", 0); h.put("Documents/a/b", 0);
        let no = |p: &str| may_not_go(h.at(), &catalog, p);
        let at = |p: &str| format!("{}/{p}", h.at());
        assert_eq!(no(&at("Library/Caches/x")), None);
        assert_eq!(no(ok.to_str().unwrap()), None);
        for p in ["", "/", "/etc", "Library/Caches/x", "/usr/bin/true"] { assert!(no(p).is_some(), "{p}"); }
        for p in ["", "Library", "Library/Caches", "Documents", "Work", "Library/Caches/../Caches/x", "Work/shop", "Library/Developer/Xcode", "Library/Developer/Xcode/Archives", "Library/Caches/gone"] { assert!(no(&at(p)).is_some(), "{p}"); }
        std::os::unix::fs::symlink(at("Documents"), at("Library/Caches/link")).unwrap();
        assert!(no(&at("Library/Caches/link")).is_some());
        assert!(no(&at("Library/Caches/link/a")).is_some(), "nor by way of a link");
    }

    #[test]
    fn only_the_room_that_would_be_free_counts() {
        let h = Home::new("room");
        let big = |p: &str| { let p = h.put(p, 0); fs::write(&p, vec![7_u8; 1 << 20]).unwrap(); p };
        let of = |p: &[&str], except: &[&str]| measure(&p.iter().map(|p| h.0.join(p)).collect::<Vec<_>>(), &except.iter().map(|p| text(&h.0.join(p))).collect::<Vec<_>>()).bytes >> 20;
        let a = big("one/a");
        big("one/inner/b");
        fs::create_dir_all(h.0.join("two")).unwrap();
        assert_eq!((of(&["one"], &[]), of(&["one"], &["one/inner"]), of(&["one/inner"], &[])), (2, 1, 1));
        // a second name for the same file: gone only when both are
        fs::hard_link(&a, h.0.join("two/a")).unwrap();
        assert_eq!((of(&["one"], &[]), of(&["two"], &[]), of(&["one", "two"], &[])), (1, 0, 2));
        fs::remove_file(h.0.join("two/a")).unwrap();
        // a copy that shares its room
        assert!(std::process::Command::new("/bin/cp").arg("-c").arg(&a).arg(h.0.join("two/copy")).status().unwrap().success());
        if shared(&a).is_some_and(|s| s.members == 2) { assert_eq!((of(&["one"], &[]), of(&["two"], &[]), of(&["one", "two"], &[])), (1, 0, 2)); }
    }

    #[test]
    fn an_open_file_is_seen_from_outside() {
        let h = Home::new("open");
        let a = h.put("one/a", 0);
        h.put("one-more/b", 0);
        let mut held = std::process::Command::new("/usr/bin/tail").arg("-f").arg(&a).stdout(std::process::Stdio::null()).spawn().unwrap();
        let of = [format!("{}/one", h.at()), format!("{}/one-more", h.at())];
        let mut seen = holders(&of);
        for _ in 0..50 { if seen[0].is_some() { break; } std::thread::sleep(Duration::from_millis(50)); seen = holders(&of); }
        held.kill().unwrap(); held.wait().unwrap();
        assert_eq!(seen, [Some("tail".into()), None]);
        assert_eq!(holders(&of), [None, None]);
    }
}
