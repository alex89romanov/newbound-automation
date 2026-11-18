use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use flowlang::datastore::DataStore;
use std::io::Write;
use std::path::{Path, PathBuf};

// Shared helpers for every automations control: where the files live
// (00-COMMON section 4.2), ids that are safe in a path, atomic writes,
// the calling user, and FLAT replies. Other controls use them as
// crate::automations::engine::files::<fn>.

/// runtime/automations beside the instance's data/ folder. Not created.
pub fn root() -> PathBuf {
    let store_root = DataStore::new().root;
    let base = store_root.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    base.join("runtime").join("automations")
}

/// An id that may be used in a file name: 1-64 of [A-Za-z0-9_-]. Ids are
/// made by the platform (unique_session_id), never taken from user text.
pub fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// A new id, unique_session_id style.
pub fn new_id() -> String {
    flowlang::flowlang::system::unique_session_id::unique_session_id()
}

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// runtime/automations, created on first use. Owner-only on Unix; on
/// Windows the user profile's ACL is what protects it.
pub fn root_dir() -> Result<PathBuf, String> {
    let r = root();
    std::fs::create_dir_all(&r)
        .map_err(|e| format!("Could not create the folder {}: {}", r.display(), e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&r, std::fs::Permissions::from_mode(0o700));
    }
    Ok(r)
}

/// A folder under runtime/automations, created if needed. Every part must
/// be a fixed folder name or a valid id, so no path is ever built from
/// arbitrary text.
pub fn sub_dir(parts: &[&str]) -> Result<PathBuf, String> {
    let mut p = root_dir()?;
    for part in parts {
        if !valid_id(part) {
            return Err(format!("'{}' is not a valid id (letters, digits, _ and - only).", part));
        }
        p = p.join(part);
    }
    std::fs::create_dir_all(&p)
        .map_err(|e| format!("Could not create the folder {}: {}", p.display(), e))?;
    Ok(p)
}

/// Writes a file atomically: a temp file in the same folder, flushed to
/// disk, then renamed over the target (rename replaces on every OS).
/// A failed write leaves the old file and no temp file behind.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("{} has no folder.", path.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = dir.join(format!(".{}.{}.tmp", name, new_id()));
    let res = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Could not write {}: {}", path.display(), e));
    }
    Ok(())
}

/// Owner read/write only (0600) on Unix; a no-op on Windows.
pub fn set_owner_only(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

/// A JSON object from a file, with a readable error.
pub fn read_json(path: &Path) -> Result<DataObject, String> {
    let s = std::fs::read_to_string(path)
        .map_err(|e| format!("Could not read {}: {}", path.display(), e))?;
    DataObject::try_from_string(&s).map_err(|_| format!("{} is not valid JSON.", path.display()))
}

/// The JSON files (*.json, not temp files) in a folder, sorted by name.
pub fn json_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_file() && name.ends_with(".json") && !name.starts_with('.') {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// The signed-in user of a session, or "" when there is none.
pub fn session_user(nn_sessionid: &str) -> String {
    if nn_sessionid.is_empty() {
        return String::new();
    }
    let globals = DataStore::globals();
    if !globals.has("system") {
        return String::new();
    }
    let system = globals.get_object("system");
    if !system.has("sessions") {
        return String::new();
    }
    let sessions = system.get_object("sessions");
    if !sessions.has(nn_sessionid) {
        return String::new();
    }
    sessions
        .get_object(nn_sessionid)
        .try_get_string("username")
        .unwrap_or_default()
}

// ---- automation records: runtime/automations/automations/<id>.json ----

pub fn automation_path(id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err(format!("'{}' is not a valid automation id.", id));
    }
    Ok(sub_dir(&["automations"])?.join(format!("{}.json", id)))
}

pub fn load_automation(id: &str) -> Result<DataObject, String> {
    let p = automation_path(id)?;
    if !p.is_file() {
        return Err(format!("There is no automation with id {}.", id));
    }
    read_json(&p)
}

pub fn store_automation(rec: &DataObject) -> Result<(), String> {
    let id = rec.try_get_string("id").unwrap_or_default();
    let p = automation_path(&id)?;
    write_atomic(&p, rec.to_string().as_bytes())
}

/// Every automation record on this instance, oldest first by creation.
/// Unreadable files are skipped and reported on stderr.
pub fn all_automations() -> Vec<DataObject> {
    let dir = match sub_dir(&["automations"]) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for p in json_files(&dir) {
        let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        if !valid_id(&stem) {
            continue;
        }
        match read_json(&p) {
            Ok(o) => out.push(o),
            Err(e) => eprintln!("automations: skipping {}", e),
        }
    }
    out.sort_by_key(|o| o.try_get_int("created").unwrap_or(0));
    out
}

/// The run folder of an automation, without creating it.
pub fn runs_path(automation_id: &str) -> Result<PathBuf, String> {
    if !valid_id(automation_id) {
        return Err(format!("'{}' is not a valid automation id.", automation_id));
    }
    Ok(root().join("runs").join(automation_id))
}

/// The newest run record of an automation (by start time), if any.
pub fn last_run(automation_id: &str) -> Option<DataObject> {
    let dir = runs_path(automation_id).ok()?;
    let mut best: Option<DataObject> = None;
    for p in json_files(&dir) {
        if let Ok(r) = read_json(&p) {
            let t = r.try_get_int("started").unwrap_or(0);
            let bt = best.as_ref().map(|b| b.try_get_int("started").unwrap_or(0)).unwrap_or(-1);
            if t > bt {
                best = Some(r);
            }
        }
    }
    best
}

// ---- run records: runtime/automations/runs/<automation>/<run>.json ----

/// The run file path (its folder is created).
pub fn run_path(automation_id: &str, run_id: &str) -> Result<PathBuf, String> {
    if !valid_id(run_id) {
        return Err(format!("'{}' is not a valid run id.", run_id));
    }
    Ok(sub_dir(&["runs", automation_id])?.join(format!("{}.json", run_id)))
}

/// The folder for a run's long step output (<step>.log files). Not created.
pub fn run_log_dir(automation_id: &str, run_id: &str) -> Result<PathBuf, String> {
    if !valid_id(run_id) {
        return Err(format!("'{}' is not a valid run id.", run_id));
    }
    Ok(runs_path(automation_id)?.join(run_id))
}

pub fn store_run(run: &DataObject) -> Result<(), String> {
    let aid = run.try_get_string("automation").unwrap_or_default();
    let rid = run.try_get_string("id").unwrap_or_default();
    write_atomic(&run_path(&aid, &rid)?, run.to_string().as_bytes())
}

/// Finds a run by id alone: (automation id, run record).
pub fn find_run(run_id: &str) -> Result<(String, DataObject), String> {
    if !valid_id(run_id) {
        return Err(format!("'{}' is not a valid run id.", run_id));
    }
    let runs = root().join("runs");
    if let Ok(rd) = std::fs::read_dir(&runs) {
        for e in rd.flatten() {
            let aid = e.file_name().to_string_lossy().to_string();
            if !valid_id(&aid) {
                continue;
            }
            let p = e.path().join(format!("{}.json", run_id));
            if p.is_file() {
                return Ok((aid, read_json(&p)?));
            }
        }
    }
    Err(format!("There is no run with id {}.", run_id))
}

/// Every run record of an automation, newest first (by start time).
pub fn runs_of(automation_id: &str) -> Vec<DataObject> {
    let mut out = Vec::new();
    if let Ok(dir) = runs_path(automation_id) {
        for p in json_files(&dir) {
            if let Ok(r) = read_json(&p) {
                out.push(r);
            }
        }
    }
    out.sort_by(|a, b| b.try_get_int("started").unwrap_or(0).cmp(&a.try_get_int("started").unwrap_or(0)));
    out
}

/// The automation ids that have a run folder (deleted automations too).
pub fn run_owners() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root().join("runs")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if valid_id(&n) && e.path().is_dir() {
                out.push(n);
            }
        }
    }
    out.sort();
    out
}

// ---- settings: runtime/automations/settings.json ----

pub const DEFAULT_KEEP_RUNS: i64 = 200;

pub fn settings() -> DataObject {
    let p = root().join("settings.json");
    let mut o = if p.is_file() { read_json(&p).unwrap_or_else(|_| DataObject::new()) } else { DataObject::new() };
    if o.try_get_int("keep_runs").is_err() {
        o.put_int("keep_runs", DEFAULT_KEEP_RUNS);
    }
    o
}

pub fn store_settings(o: &DataObject) -> Result<(), String> {
    write_atomic(&root_dir()?.join("settings.json"), o.to_string().as_bytes())
}

// ---- engine state shared by every loaded generation of this library ----
// Kept in the platform's globals (not Rust statics), so a hot-reloaded
// dylib still sees runs started by the previous one.

static STATE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Serializes read-modify-write of the engine state.
pub fn state_lock() -> std::sync::MutexGuard<'static, ()> {
    STATE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// globals.automations_engine: {active: {automation: run}, queue:
/// {automation: [run]}, cancel: {run: true}, current: {run: {step, kind}},
/// slots: {...}} (each created on first use).
pub fn engine_state(part: &str) -> DataObject {
    let mut g = DataStore::globals();
    if !g.has("automations_engine") {
        g.put_object("automations_engine", DataObject::new());
    }
    let mut st = g.get_object("automations_engine");
    if !st.has(part) {
        st.put_object(part, DataObject::new());
    }
    st.get_object(part)
}

// ---- integration hooks (wired when the other sessions' work is merged) ----

/// The values of the named secrets. Session 3's vault provides
/// `resolve(names) -> Result<HashMap<name, value>, String>`; at merge this
/// body calls it. Until then an instance has no vault.
pub fn resolve_secrets(names: &[String]) -> Result<std::collections::HashMap<String, String>, String> {
    if names.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    Err(format!("This instance has no vault yet, so {{{{secret:{}}}}} can't be used.", names[0]))
}

// ---- FLAT replies: {status: "ok", data} or {status: "err", msg} ----

pub fn reply_err(msg: &str) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("status", "err");
    o.put_string("msg", msg);
    o
}

pub fn reply_ok(data: Data) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("status", "ok");
    o.set_property("data", data);
    o
}

pub fn reply_obj(data: DataObject) -> DataObject {
    reply_ok(Data::DObject(data.data_ref))
}

pub fn reply_list(data: DataArray) -> DataObject {
    reply_ok(Data::DArray(data.data_ref))
}

/// A boolean param that may arrive as a boolean, a string or null (Any).
pub fn flag(d: &Data) -> bool {
    match d {
        Data::DBoolean(b) => *b,
        Data::DString(s) => s == "true" || s == "1",
        Data::DInt(i) => *i != 0,
        _ => false,
    }
}

// ---- in-store test_* commands: {status, all_ok, fails, checks: [{check, level, detail}]} ----

/// Adds one check (level ok or fail) to a test_* reply.
pub fn check_item(checks: &mut DataArray, name: &str, ok: bool, detail: &str) {
    let mut c = DataObject::new();
    c.put_string("check", name);
    c.put_string("level", if ok { "ok" } else { "fail" });
    c.put_string("detail", detail);
    checks.push_object(c);
}

/// The FLAT reply of a test_* command.
pub fn checks_reply(checks: DataArray) -> DataObject {
    let fails = checks.objects().iter().filter(|c| c.object().try_get_string("level").map(|l| l == "fail").unwrap_or(false)).count();
    let mut o = DataObject::new();
    o.put_string("status", "ok");
    o.put_boolean("all_ok", fails == 0);
    o.put_int("fails", fails as i64);
    o.put_array("checks", checks);
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_safe_in_paths() {
        assert!(valid_id("k3x9_a-B"));
        for bad in ["", "../x", "a/b", "a\\b", "..", ".", "a b", "a.json", "é"] {
            assert!(!valid_id(bad), "{:?} must be refused", bad);
        }
        assert!(!valid_id(&"a".repeat(65)));
    }

    #[test]
    fn atomic_write_replaces_and_leaves_no_temp_file() {
        let dir = std::env::temp_dir().join(format!("au-files-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("x.json");
        write_atomic(&p, b"{\"a\":1}").unwrap();
        write_atomic(&p, b"{\"a\":2}").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "{\"a\":2}");
        let names: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten()
            .map(|e| e.file_name().to_string_lossy().to_string()).collect();
        assert_eq!(names, vec!["x.json".to_string()]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn flags_accept_the_shapes_http_sends() {
        assert!(flag(&Data::DBoolean(true)));
        assert!(flag(&Data::DString("true".into())));
        assert!(!flag(&Data::DString("false".into())));
        assert!(!flag(&Data::DNull));
    }
}

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        files()
    }));
    match ax {
        Ok(ax) => {
            let mut result_obj = DataObject::new();
    result_obj.put_object("a", ax);
            result_obj
        }
        Err(err) => {
            let mut err_obj = DataObject::new();
            err_obj.put_string("status", "err");

            let msg = if let Some(s) = err.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = err.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic occurred".to_string()
            };

            err_obj.put_string("msg", &msg);
            // Wrapped in the same `a` envelope a successful return uses.
            // Unwrapped, callers that unpack the envelope (newbound's
            // format_result, for one) report an opaque 500 — "Not an object:
            // DString(\"err\")" — instead of this message.
            let mut result_obj = DataObject::new();
            result_obj.put_object("a", err_obj);
            result_obj
        }
    }
}

pub fn files() -> DataObject {
let mut o = DataObject::new();
let r = root();
o.put_string("root", &r.display().to_string());
o.put_boolean("exists", r.is_dir());
o.put_int("automations", all_automations().len() as i64);
reply_obj(o)
}
