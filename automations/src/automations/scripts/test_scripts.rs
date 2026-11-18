use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::scripts::run::*;
use std::time::Instant;

// automations.scripts.test_scripts: the runner's checks, runnable from the
// IDE. Pure planning for every OS, masking, and three short real runs on
// this machine's default shell (output, a killed timeout, the temp file
// gone). Takes about two seconds.

struct Checks {
    list: DataArray,
    all_ok: bool,
}

impl Checks {
    fn add(&mut self, name: &str, ok: bool, detail: &str) {
        let mut c = DataObject::new();
        c.put_string("check", name);
        c.put_string("level", if ok { "pass" } else { "fail" });
        c.put_boolean("ok", ok);
        c.put_string("detail", detail);
        self.list.push_object(c);
        if !ok {
            self.all_ok = false;
        }
    }
}

fn obj(pairs: &[(&str, Data)]) -> DataObject {
    let mut o = DataObject::new();
    for (k, v) in pairs {
        o.set_property(k, v.clone());
    }
    o
}

fn tmp_scripts() -> usize {
    std::fs::read_dir(crate::automations::engine::files::root().join("tmp")).map(|r| r.count()).unwrap_or(0)
}

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_scripts()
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

pub fn test_scripts() -> DataObject {
let mut c = Checks { list: DataArray::new(), all_ok: true };
let os = std::env::consts::OS;

// Planning, every OS.
let p = plan("linux", "bash", "/t/s.sh", &[]);
c.add("plan linux bash", p == Ok(vec!["bash".to_string(), "/t/s.sh".to_string()]), &format!("{:?}", p));
let p = plan("windows", "cmd", "C:\\t\\s.cmd", &[]);
c.add("plan windows cmd", p.as_ref().map(|v| v.join(" ")) == Ok("cmd /d /c C:\\t\\s.cmd".to_string()), &format!("{:?}", p));
let p = plan("macos", "pwsh", "/t/s.ps1", &[]);
c.add("plan macos pwsh", p.as_ref().map(|v| v.contains(&"-NonInteractive".to_string())).unwrap_or(false), &format!("{:?}", p));
c.add("plan freebsd cmd refused", plan("freebsd", "cmd", "f", &[]).is_err(), "");
c.add("default shell linux", default_shell("linux", &[]) == "sh", "");
c.add("default shell windows", default_shell("windows", &["powershell"]) == "powershell" && default_shell("windows", &["pwsh"]) == "pwsh", "");
c.add("cmd gets CRLF", script_bytes("cmd", "a\nb") == b"a\r\nb".to_vec(), "");
c.add("missing bash sentence", missing_shell_message("m", "Linux", "bash") == "bash isn't installed on m (Linux). Use sh, or install bash.", "");
let secrets = vec!["s3cretvalue".to_string()];
let m = mask(&format!("a s3cretvalue b {} c {}", base64_std("s3cretvalue"), url_encode("s3cretvalue")), &secrets);
c.add("mask plain, base64, url", m == "a •••• b •••• c ••••", &m);

// Real runs on this machine.
let (shell, hello, sleeper) = if os == "windows" {
    ("default", "Write-Output hi", "Start-Sleep -Seconds 30")
} else {
    ("sh", "echo hi; echo err >&2; exit 3", "sleep 30 & sleep 30; wait")
};
let before = tmp_scripts();
let r = run_script(&obj(&[("shell", Data::DString(shell.into())), ("script", Data::DString(hello.into()))]));
let detail = r.to_string();
if os == "windows" {
    c.add("run prints", r.get_string("status") == "ok" && r.get_string("stdout").trim() == "hi", &detail);
} else {
    c.add("run prints and fails honestly", r.get_string("status") == "ok" && !r.get_boolean("ok") && r.get_int("exit_code") == 3
        && r.get_string("stdout") == "hi\n" && r.get_string("stderr") == "err\n", &detail);
}
let t0 = Instant::now();
let r = run_script(&obj(&[("shell", Data::DString(shell.into())), ("script", Data::DString(sleeper.into())), ("timeout_secs", Data::DInt(1))]));
let secs = t0.elapsed().as_secs_f64();
c.add("timeout kills the tree", r.get_boolean("timed_out") && !r.get_boolean("ok") && secs < 8.0, &format!("{:.1} s", secs));
c.add("temp script files are removed", tmp_scripts() == before, &format!("{} before, {} after", before, tmp_scripts()));
let r = run_script(&obj(&[("shell", Data::DString("fish-shell".into()))]));
c.add("unknown shell refused", r.get_string("status") == "err", &r.try_get_string("msg").unwrap_or_default());

let mut o = DataObject::new();
o.put_string("status", "ok");
o.put_boolean("all_ok", c.all_ok);
o.put_array("checks", c.list);
o

}
