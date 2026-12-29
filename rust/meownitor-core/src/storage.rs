use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::date::CivilDate;
use crate::gcp_ledger::materialize_recurring_grants;
use crate::gcp_models::GcpLedgerState;

static STORAGE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn lock_storage() -> std::sync::MutexGuard<'static, ()> {
    let m = STORAGE_LOCK.get_or_init(|| Mutex::new(()));
    match m.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn state_file_path(data_dir: &str) -> PathBuf {
    Path::new(data_dir).join("gcp_ledger.json")
}

/// Loads persisted GCP ledger state (an empty one before the first), materializes any due
/// recurring monthly grants, and persists atomically if updated.
pub fn load_state(data_dir: &str) -> Result<GcpLedgerState, String> {
    let _guard = lock_storage();
    load_state_unlocked(data_dir)
}

fn load_state_unlocked(data_dir: &str) -> Result<GcpLedgerState, String> {
    let path = state_file_path(data_dir);
    let mut state = if path.exists() {
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("無法讀取帳本檔案 ({}): {e}", path.display()))?;
        serde_json::from_str::<GcpLedgerState>(&raw)
            .map_err(|e| format!("帳本 JSON 解析失敗：{e}"))?
    } else {
        GcpLedgerState::default()
    };

    if materialize_recurring_grants(&mut state.grants, &state.recurring_rules, CivilDate::today_local()) {
        save_state_unlocked(data_dir, &state)?;
    }
    Ok(state)
}

pub fn mutate_state<F, R>(data_dir: &str, f: F) -> Result<R, String>
where
    F: FnOnce(&mut GcpLedgerState) -> Result<R, String>,
{
    let _guard = lock_storage();
    let mut state = load_state_unlocked(data_dir)?;
    let out = f(&mut state)?;
    save_state_unlocked(data_dir, &state)?;
    Ok(out)
}

fn save_state_unlocked(data_dir: &str, state: &GcpLedgerState) -> Result<(), String> {
    let dir = Path::new(data_dir);
    fs::create_dir_all(dir).map_err(|e| format!("無法建立資料目錄：{e}"))?;

    let target = state_file_path(data_dir);
    let tmp = dir.join(format!(".gcp_ledger.{}.tmp", std::process::id()));
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("序列化帳本失敗：{e}"))?;

    {
        let mut file = fs::File::create(&tmp).map_err(|e| format!("建立暫存帳本失敗：{e}"))?;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
        file.write_all(json.as_bytes())
            .map_err(|e| format!("寫入帳本失敗：{e}"))?;
        file.sync_all().map_err(|e| format!("同步帳本磁碟失敗：{e}"))?;
    }

    fs::rename(&tmp, &target).map_err(|e| format!("原子替換帳本檔案失敗：{e}"))?;
    Ok(())
}
