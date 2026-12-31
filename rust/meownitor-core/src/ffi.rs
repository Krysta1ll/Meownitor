use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use serde::Serialize;

use crate::catalog;
use crate::date::{now_unix_secs, CivilDate};
use crate::gcp_bigquery::{discover_billing_tables, sync_month_from_bigquery};
use crate::gcp_ledger::{compute_monthly_report, report_to_csv};
use crate::gcp_models::{CreditGrant, GcpConfig, RecurringGrantRule};
use crate::storage::{load_state, mutate_state};
use crate::junk;
use crate::sys_metrics::collect_processes_native;

#[derive(Serialize)]
struct FfiEnvelope<T: Serialize> {
    ok: bool,
    data: Option<T>,
    error: Option<String>,
}

fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
}

fn into_c_string(s: String) -> *mut c_char {
    // Strip interior NULs defensively so CString::new never fails
    let clean = if s.as_bytes().contains(&0) {
        s.replace('\0', "")
    } else {
        s
    };
    CString::new(clean)
        .unwrap_or_else(|_| CString::new("{}").unwrap())
        .into_raw()
}

fn json_ok<T: Serialize>(data: T) -> *mut c_char {
    let env = FfiEnvelope {
        ok: true,
        data: Some(data),
        error: None,
    };
    into_c_string(serde_json::to_string(&env).unwrap_or_else(|_| "{\"ok\":false}".into()))
}

fn json_err(err: impl Into<String>) -> *mut c_char {
    let env: FfiEnvelope<()> = FfiEnvelope {
        ok: false,
        data: None,
        error: Some(err.into()),
    };
    into_c_string(serde_json::to_string(&env).unwrap_or_else(|_| "{\"ok\":false}".into()))
}

#[no_mangle]
pub extern "C" fn meow_core_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

#[no_mangle]
pub extern "C" fn meow_core_processes_json() -> *mut c_char {
    let list = collect_processes_native();
    json_ok(list)
}

fn heard<T: serde::de::DeserializeOwned>(json: *const c_char) -> Result<T, String> {
    serde_json::from_str(&cstr_to_string(json)).map_err(|e| e.to_string())
}

/// What can be cleaned away. `apps` are the programs that are here: `[{"id": …, "name": …}]`.
#[no_mangle]
pub extern "C" fn meow_core_find_json(home_dir: *const c_char, own_catalog: *const c_char, apps: *const c_char) -> *mut c_char {
    let home = cstr_to_string(home_dir);
    if home.is_empty() {
        return json_err("home_dir 為空");
    }
    match catalog::load(std::path::Path::new(&cstr_to_string(own_catalog))).and_then(|c| Ok((c, heard::<Vec<junk::Installed>>(apps)?))) {
        Ok((c, apps)) => json_ok(junk::find(&home, &c, &apps)),
        Err(e) => json_err(e),
    }
}

/// How much more room there would be without these paths, leaving out what lies in `except`, and when a file in them was last written (seconds since 1970, 0 without any).
#[no_mangle]
pub extern "C" fn meow_core_measure(paths: *const c_char, except: *const c_char, newest: *mut f64) -> u64 {
    let m = junk::measure(&heard::<Vec<String>>(paths).unwrap_or_default(), &heard::<Vec<String>>(except).unwrap_or_default());
    if !newest.is_null() {
        unsafe { *newest = m.newest_secs() };
    }
    m.bytes
}

/// For each of the paths, the name of a program that is at work in it, or null.
#[no_mangle]
pub extern "C" fn meow_core_holders_json(paths: *const c_char) -> *mut c_char {
    match heard::<Vec<String>>(paths) {
        Ok(p) => json_ok(junk::holders(&p)),
        Err(e) => json_err(e),
    }
}

/// For each of the paths, why it must not go, or null.
#[no_mangle]
pub extern "C" fn meow_core_may_not_go_json(home_dir: *const c_char, own_catalog: *const c_char, paths: *const c_char) -> *mut c_char {
    let home = cstr_to_string(home_dir);
    match catalog::load(std::path::Path::new(&cstr_to_string(own_catalog))).and_then(|c| Ok((c, heard::<Vec<String>>(paths)?))) {
        Ok((c, paths)) => json_ok(paths.iter().map(|p| junk::may_not_go(&home, &c, p)).collect::<Vec<_>>()),
        Err(e) => json_err(e),
    }
}

/// The built-in catalog with the person's own parts in it.
#[no_mangle]
pub extern "C" fn meow_core_catalog_json(own_catalog: *const c_char) -> *mut c_char {
    match catalog::load(std::path::Path::new(&cstr_to_string(own_catalog))) {
        Ok(c) => json_ok(c),
        Err(e) => json_err(e),
    }
}

/// The built-in catalog as it is written, to begin one's own from.
#[no_mangle]
pub extern "C" fn meow_core_catalog_text() -> *mut c_char {
    into_c_string(catalog::BUILT_IN.to_string())
}

/// A figure as people read it (`meownitor_scene::unit::say`).
#[no_mangle]
pub extern "C" fn meow_core_say(unit: *const c_char, value: f64, bits: bool, fahrenheit: bool) -> *mut c_char {
    let taste = meownitor_scene::unit::Taste { bits, fahrenheit };
    into_c_string(meownitor_scene::unit::say(&cstr_to_string(unit), value as f32, taste))
}

#[no_mangle]
pub extern "C" fn meow_core_dir_size_bytes(path: *const c_char) -> u64 {
    let p = cstr_to_string(path);
    if p.is_empty() {
        return 0;
    }
    junk::measure(&[p], &[]).bytes
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_load_report_json(
    data_dir: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let month = cstr_to_string(billing_month);
    match load_state(&dir) {
        Ok(state) => {
            let report = compute_monthly_report(&state, &month, CivilDate::today_local());
            json_ok(report)
        }
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_get_state_json(data_dir: *const c_char) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    match load_state(&dir) {
        Ok(state) => json_ok(state),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_save_config_json(
    data_dir: *const c_char,
    config_json: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let raw = cstr_to_string(config_json);
    let month = cstr_to_string(billing_month);
    let parsed: GcpConfig = match serde_json::from_str(&raw) {
        Ok(c) => c,
        Err(e) => return json_err(format!("設定 JSON 解析失敗：{e}")),
    };

    match mutate_state(&dir, |state| {
        state.config = parsed;
        Ok(compute_monthly_report(state, &month, CivilDate::today_local()))
    }) {
        Ok(report) => json_ok(report),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_upsert_grant_json(
    data_dir: *const c_char,
    grant_json: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let raw = cstr_to_string(grant_json);
    let month = cstr_to_string(billing_month);
    let grant: CreditGrant = match serde_json::from_str(&raw) {
        Ok(g) => g,
        Err(e) => return json_err(format!("抵免額 JSON 格式錯誤：{e}")),
    };

    match mutate_state(&dir, |state| {
        if let Some(existing) = state.grants.iter_mut().find(|g| g.id == grant.id) {
            *existing = grant;
        } else {
            state.grants.push(grant);
        }
        Ok(compute_monthly_report(state, &month, CivilDate::today_local()))
    }) {
        Ok(report) => json_ok(report),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_delete_grant_json(
    data_dir: *const c_char,
    grant_id: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let id = cstr_to_string(grant_id);
    let month = cstr_to_string(billing_month);

    match mutate_state(&dir, |state| {
        state.grants.retain(|g| g.id != id);
        Ok(compute_monthly_report(state, &month, CivilDate::today_local()))
    }) {
        Ok(report) => json_ok(report),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_upsert_rule_json(
    data_dir: *const c_char,
    rule_json: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let raw = cstr_to_string(rule_json);
    let month = cstr_to_string(billing_month);
    let rule: RecurringGrantRule = match serde_json::from_str(&raw) {
        Ok(r) => r,
        Err(e) => return json_err(format!("週期規則 JSON 格式錯誤：{e}")),
    };

    match mutate_state(&dir, |state| {
        if let Some(existing) = state.recurring_rules.iter_mut().find(|r| r.id == rule.id) {
            *existing = rule;
        } else {
            state.recurring_rules.push(rule);
        }
        Ok(compute_monthly_report(state, &month, CivilDate::today_local()))
    }) {
        Ok(report) => json_ok(report),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_delete_rule_json(
    data_dir: *const c_char,
    rule_id: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let id = cstr_to_string(rule_id);
    let month = cstr_to_string(billing_month);

    match mutate_state(&dir, |state| {
        state.recurring_rules.retain(|r| r.id != id);
        Ok(compute_monthly_report(state, &month, CivilDate::today_local()))
    }) {
        Ok(report) => json_ok(report),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_discover_bq_json(data_dir: *const c_char) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    match load_state(&dir) {
        Ok(state) => json_ok(discover_billing_tables(&state.config)),
        Err(e) => json_err(e),
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_sync_bigquery_json(
    data_dir: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let month = cstr_to_string(billing_month);
    let state = match load_state(&dir) {
        Ok(s) => s,
        Err(e) => return json_err(e),
    };

    match sync_month_from_bigquery(&state.config, &month) {
        Ok(synced) => match mutate_state(&dir, |st| {
            if let Some(existing) = st
                .synced_months
                .iter_mut()
                .find(|m| m.billing_month == synced.billing_month)
            {
                *existing = synced;
            } else {
                st.synced_months.push(synced);
            }
            st.last_sync_at_epoch = Some(now_unix_secs());
            st.last_sync_error = None;
            Ok(compute_monthly_report(st, &month, CivilDate::today_local()))
        }) {
            Ok(report) => json_ok(report),
            Err(e) => json_err(e),
        },
        Err(sync_err) => {
            let _ = mutate_state(&dir, |st| {
                st.last_sync_error = Some(sync_err.clone());
                Ok(())
            });
            json_err(sync_err)
        }
    }
}

#[no_mangle]
pub extern "C" fn meow_core_gcp_export_csv(
    data_dir: *const c_char,
    billing_month: *const c_char,
) -> *mut c_char {
    let dir = cstr_to_string(data_dir);
    let month = cstr_to_string(billing_month);
    match load_state(&dir) {
        Ok(state) => {
            let report = compute_monthly_report(&state, &month, CivilDate::today_local());
            json_ok(report_to_csv(&report))
        }
        Err(e) => json_err(e),
    }
}
