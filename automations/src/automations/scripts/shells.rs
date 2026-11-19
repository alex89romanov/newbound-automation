use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::scripts::run::*;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

// automations.scripts.shells (2-SCRIPTS S3): the shells on this machine,
// so the editor offers only those. Versions come from each shell (2 s
// timeout each); the answer is cached for 60 s.

pub const CACHE_FOR: Duration = Duration::from_secs(60);

/// The arguments that make a shell print its version.
pub fn version_args(shell: &str) -> Vec<&'static str> {
    match shell {
        "powershell" => vec!["-NoProfile", "-NonInteractive", "-Command", "$PSVersionTable.PSVersion.ToString()"],
        "cmd" => vec!["/d", "/c", "ver"],
        _ => vec!["--version"],
    }
}

/// The shells worth looking for on an OS (cmd only on Windows).
pub fn shells_for(os: &str) -> Vec<&'static str> {
    SHELL_PROGRAMS.iter().copied().filter(|s| *s != "cmd" || os == "windows").collect()
}

/// The first non-empty line of what a successful run printed.
pub fn first_line(stdout: &str, stderr: &str) -> String {
    let src = if stdout.trim().is_empty() { stderr } else { stdout };
    src.lines().map(|l| l.trim()).find(|l| !l.is_empty()).unwrap_or("").chars().take(200).collect()
}

fn version_of(shell: &str, program: &std::path::Path) -> String {
    let spec = Spec {
        program: program.to_path_buf(),
        args: version_args(shell).into_iter().map(|s| s.to_string()).collect(),
        cmd_file: None,
        cwd: None,
        env: vec![],
        stdin: None,
        timeout: Duration::from_secs(2),
        key: None,
        log: None,
        redact: vec![],
        marker: None,
    };
    match spawn_and_wait(spec) {
        // dash has no --version: an error exit means "unknown", not a version.
        Ok(o) if o.exit_code == 0 => first_line(&o.stdout, &o.stderr),
        _ => String::new(),
    }
}

fn cache() -> &'static Mutex<Option<(Instant, String)>> {
    static C: OnceLock<Mutex<Option<(Instant, String)>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(None))
}

/// This machine's shells: {status, os, os_label, machine, default, as_root, shells, missing}.
pub fn list_shells() -> DataObject {
    {
        let c = cache().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, json)) = c.as_ref() {
            if t.elapsed() < CACHE_FOR {
                if let Ok(o) = DataObject::try_from_string(json) {
                    return o;
                }
            }
        }
    }
    let os = std::env::consts::OS;
    let path = std::env::var("PATH").unwrap_or_default();
    let mut list = DataArray::new();
    let mut missing = DataArray::new();
    let mut found: Vec<&str> = Vec::new();
    for sh in shells_for(os) {
        match find_shell(sh, &path) {
            Some(p) => {
                let mut o = DataObject::new();
                o.put_string("name", sh);
                o.put_string("path", &p.display().to_string());
                o.put_string("version", &version_of(sh, &p));
                list.push_object(o);
                found.push(sh);
            }
            None => missing.push_string(sh),
        }
    }
    let mut r = DataObject::new();
    r.put_string("status", "ok");
    r.put_string("os", os);
    r.put_string("os_label", &this_os_label());
    r.put_string("machine", &machine_name());
    r.put_string("default", &default_shell(os, &found));
    r.put_boolean("as_root", as_root());
    r.put_array("shells", list);
    r.put_array("missing", missing);
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), r.to_string()));
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_arguments() {
        assert_eq!(version_args("bash"), vec!["--version"]);
        assert_eq!(version_args("pwsh"), vec!["--version"]);
        assert_eq!(version_args("powershell")[3], "$PSVersionTable.PSVersion.ToString()");
        assert_eq!(version_args("cmd"), vec!["/d", "/c", "ver"]);
    }

    #[test]
    fn cmd_is_only_looked_for_on_windows() {
        assert!(shells_for("windows").contains(&"cmd"));
        assert!(!shells_for("linux").contains(&"cmd"));
        assert!(!shells_for("macos").contains(&"cmd"));
        assert!(shells_for("macos").contains(&"zsh"));
    }

    #[test]
    fn first_line_of_output() {
        assert_eq!(first_line("\nGNU bash, version 5.2.21(1)-release\nmore", ""), "GNU bash, version 5.2.21(1)-release");
        assert_eq!(first_line("", "Python 2.7.18\n"), "Python 2.7.18");
        assert_eq!(first_line("  ", ""), "");
    }
}

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        shells()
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

pub fn shells() -> DataObject {
list_shells()

}
