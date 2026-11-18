//! automations.scripts (2-SCRIPTS S1-S4): X01-X14 over HTTP.
//!
//! The scripts use sh, which every Unix has; on Windows these cases are
//! skipped (the planning for Windows is covered by the unit tests and
//! test_scripts). Process-group checks use libc kill(-pgid, 0), so they
//! work on Linux and macOS without /proc.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::fs;
use std::time::{Duration, Instant};

const PARAMS: [&str; 11] = ["shell", "script", "argv", "cwd", "env", "stdin", "timeout_secs", "run_id", "step_id", "automation_id", "redact"];

/// The run params as JSON: every declared param, null unless given.
/// Values are JSON literals.
fn args(given: &[(&str, &str)]) -> String {
    let mut parts = Vec::new();
    for p in PARAMS {
        let v = given.iter().find(|(k, _)| *k == p).map(|(_, v)| v.to_string());
        let v = v.unwrap_or_else(|| if p == "shell" { "\"\"".to_string() } else { "null".to_string() });
        parts.push(format!("\"{}\":{}", p, v));
    }
    format!("{{{}}}", parts.join(","))
}

fn js(s: &str) -> String {
    let mut o = DataObject::new();
    o.put_string("s", s);
    let t = o.to_string();
    // {"s":"..."} -> "..."
    t[5..t.len() - 1].to_string()
}

fn run(c: &mut Client, given: &[(&str, &str)]) -> DataObject {
    let r = c.exec_cmd("automations", "scripts", "run", &args(given));
    r.json()
}

fn ran(c: &mut Client, given: &[(&str, &str)]) -> DataObject {
    let j = run(c, given);
    assert_eq!(j.get_string("status"), "ok", "the script should have run: {}", j.to_string());
    j
}

fn refused(c: &mut Client, given: &[(&str, &str)]) -> String {
    let j = run(c, given);
    assert_eq!(j.get_string("status"), "err", "expected a refusal: {}", j.to_string());
    j.get_string("msg")
}

#[cfg(unix)]
fn group_alive(pgid: i32) -> bool {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe { kill(-pgid, 0) == 0 }
}

/// The shell's pid, which a script prints first with `echo $$`; the
/// runner made it the process group id.
fn first_pid(stdout: &str) -> i32 {
    stdout.lines().next().unwrap_or("").trim().parse().expect("the script printed its pid first")
}

fn tmp_entries(inst: &Instance) -> usize {
    fs::read_dir(inst.data_dir().join("tmp")).map(|r| r.count()).unwrap_or(0)
}

#[cfg(unix)]
#[test]
fn x01_exit_code_and_both_streams() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("echo hi; echo err >&2; exit 3"))]);
    assert!(!j.get_boolean("ok"));
    assert_eq!(j.get_int("exit_code"), 3);
    assert_eq!(j.get_string("stdout"), "hi\n");
    assert_eq!(j.get_string("stderr"), "err\n");
    assert!(!j.get_boolean("timed_out"));
    assert!(!j.get_boolean("cancelled"));
    assert_eq!(j.get_string("shell"), "sh");
    assert_eq!(j.get_string("os"), std::env::consts::OS);
    assert!(j.get_string("program").ends_with("sh"));
    assert!(j.has("as_root") && j.has("ms"));
}

#[cfg(unix)]
#[test]
fn x02_argv_is_never_interpreted() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"none\""), ("argv", r#"["printf","%s","a b"]"#)]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert_eq!(j.get_string("stdout"), "a b");
    // A shell would expand these; argv passes them through.
    let j = ran(&mut c, &[("shell", "\"none\""), ("argv", r#"["printf","%s|","$HOME","*","`id`"]"#)]);
    assert_eq!(j.get_string("stdout"), "$HOME|*|`id`|");
    // Empty argv is a sentence, not a crash.
    let m = refused(&mut c, &[("shell", "\"none\""), ("argv", "[]")]);
    assert!(m.contains("argv is empty"), "{}", m);
}

#[cfg(unix)]
#[test]
fn x03_script_text_runs_unchanged() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let special = "quotes \" ' and $HOME and `id` and $(id) and \\n ünïcödé ✓ 日本\n";
    let filler: String = (0..2000).map(|i| format!("line {:04} {}\n", i, "z".repeat(90))).collect();
    let payload = format!("{}{}", special, filler);
    assert!(payload.len() > 200_000);
    let script = format!("cat <<'EOF_X03'\n{}EOF_X03\n", payload);
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js(&script))]);
    assert!(j.get_boolean("ok"), "{}", j.get_string("stderr"));
    assert_eq!(j.get_string("stdout"), payload);
}

#[cfg(unix)]
#[test]
fn x04_timeout_kills_the_whole_tree() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("echo $$; sleep 30 & sleep 30; wait")), ("timeout_secs", "2")]);
    assert!(j.get_boolean("timed_out"), "{}", j.to_string());
    assert!(!j.get_boolean("ok"));
    assert!(j.get_int("ms") < 7000, "took {} ms", j.get_int("ms"));
    let pgid = first_pid(&j.get_string("stdout"));
    assert!(!group_alive(pgid), "process group {} still has processes (a sleep survived)", pgid);
    assert!(j.get_string("error").contains("timeout"));
}

#[cfg(unix)]
#[test]
fn x05_big_output_no_deadlock_head_tail_and_log() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    // 5 MB on stdout and 1 MB on stderr at the same time.
    let line = "x".repeat(99);
    let script = format!(
        "awk 'BEGIN{{for(i=0;i<50000;i++) print \"{l}\"}}' & awk 'BEGIN{{for(i=0;i<10000;i++) print \"{l}\"}}' >&2; wait; echo END",
        l = line
    );
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js(&script)), ("run_id", "\"r5\""), ("step_id", "\"s5\""), ("automation_id", "\"a5\"")]);
    assert!(j.get_boolean("ok"), "{}", j.get_string("stderr"));
    assert_eq!(j.get_int("stdout_bytes"), 5_000_004);
    assert_eq!(j.get_int("stderr_bytes"), 1_000_000);
    let out = j.get_string("stdout");
    assert!(out.starts_with(&line));
    assert!(out.ends_with("END\n"));
    assert!(out.contains(" bytes cut …"), "the cut marker is missing");
    assert!(out.len() < 1_100_000);
    let log = inst.data_dir().join("runs").join("a5").join("r5").join("s5.log");
    let size = fs::metadata(&log).expect("the step log exists").len();
    // stdout as is; each of the 10 000 stderr lines with "[stderr] " (9 bytes) in front.
    assert_eq!(size, 5_000_004 + 1_000_000 + 10_000 * 9);
    assert!(j.get_string("log").ends_with("s5.log"), "{}", j.get_string("log"));
}

#[test]
fn x06_missing_shell_is_a_sentence() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let m = refused(&mut c, &[("shell", "\"bash\""), ("script", &js("echo x")), ("env", r#"{"PATH":"/nonexistent-au-x06"}"#)]);
    assert!(m.starts_with("bash isn't installed on "), "{}", m);
    assert!(m.ends_with("Use sh, or install bash.") || m.ends_with("Use powershell, or install bash."), "{}", m);
    assert!(m.contains('(') && m.contains(')'), "names the OS: {}", m);
}

#[cfg(unix)]
#[test]
fn x07_cwd_missing_and_default() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let m = refused(&mut c, &[("shell", "\"sh\""), ("script", &js("pwd")), ("cwd", "\"/nonexistent-au-x07\"")]);
    assert!(m.contains("/nonexistent-au-x07") && m.contains("doesn't exist"), "{}", m);
    let work = inst.data_dir().join("work");
    let _ = fs::remove_dir_all(&work);
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("pwd"))]);
    assert!(work.is_dir(), "the default working folder is created");
    let pwd = j.get_string("stdout");
    assert!(pwd.trim_end().ends_with("runtime/automations/work"), "{}", pwd);
    let dir = std::env::temp_dir();
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("pwd -P")), ("cwd", &js(&dir.display().to_string()))]);
    assert_eq!(j.get_string("stdout").trim_end(), dir.canonicalize().unwrap().display().to_string());
}

#[cfg(unix)]
#[test]
fn x08_env_arrives_and_secrets_are_masked_everywhere() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("echo \"$AU_FOO\" \"$NEWBOUND_AUTOMATION_RUN\" \"$NEWBOUND_AUTOMATION_STEP\"")),
                          ("env", r#"{"AU_FOO":"bar baz"}"#), ("run_id", "\"r8a\""), ("step_id", "\"s8a\""), ("automation_id", "\"a8\"")]);
    assert_eq!(j.get_string("stdout"), "bar baz r8a s8a\n");

    // Live step_output events: subscribe first.
    let mut ws = c.websocket();
    ws.send_text(r#"sub {"app":"automations","event":"step_output"}"#);
    std::thread::sleep(Duration::from_millis(300));

    let secret = "Tr0ub@dor 3x";
    let b64 = "VHIwdWJAZG9yIDN4"; // base64 of the secret
    let url = "Tr0ub%40dor%203x"; // URL-encoded
    let script = format!("echo \"pw={s}\"; echo \"b64={b}\" >&2; echo \"url={u}\"; sleep 2.5; echo \"again {s}\"; echo done", s = secret, b = b64, u = url);
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js(&script)), ("env", &format!(r#"{{"AU_S":"{}"}}"#, secret)),
                          ("redact", &format!(r#"["{}"]"#, secret)), ("run_id", "\"r8\""), ("step_id", "\"s8\""), ("automation_id", "\"a8\"")]);
    let out = j.get_string("stdout");
    let err = j.get_string("stderr");
    assert_eq!(out, "pw=••••\nurl=••••\nagain ••••\ndone\n", "stdout");
    assert_eq!(err, "b64=••••\n");
    let log = fs::read_to_string(inst.data_dir().join("runs/a8/r8/s8.log")).unwrap();
    assert!(!log.contains(secret) && !log.contains(b64) && !log.contains(url), "the log holds the secret: {}", log);
    let mut lines: Vec<&str> = log.lines().collect();
    lines.sort();
    assert_eq!(lines, vec!["[stderr] b64=••••", "again ••••", "done", "pw=••••", "url=••••"], "log lines: {:?}", log);

    // Events: at least one while running and the last one with "done".
    let mut seen = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        let t = ws.recv_text();
        if t.contains("step_output") && t.contains("\"r8\"") {
            assert!(!t.contains(secret) && !t.contains(b64) && !t.contains(url), "an event holds the secret: {}", t);
            let done = t.contains("done");
            seen.push(t);
            if done {
                break;
            }
        }
    }
    assert!(seen.len() >= 2, "expected a live event and a final one, got {:?}", seen);
    assert!(seen.iter().any(|t| t.contains("pw=••••")), "{:?}", seen);
    // Every tail line is (the start of) one real line: the streams never mix inside a line.
    let real = ["pw=••••", "[stderr] b64=••••", "url=••••", "again ••••", "done"];
    for t in &seen {
        let tail = DataObject::from_string(t).get_object("data").get_string("tail");
        for line in tail.lines() {
            assert!(real.iter().any(|r| r.starts_with(line)), "a mixed line {:?} in the tail {:?}", line, tail);
        }
    }
    let last = DataObject::from_string(seen.last().unwrap()).get_object("data");
    assert_eq!(last.get_string("run"), "r8");
    assert_eq!(last.get_string("step"), "s8");
    assert!(last.get_int("bytes") > 0);
}

#[cfg(unix)]
#[test]
fn x09_stdin_given_or_closed() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("read x; echo \"got $x\"")), ("stdin", "\"hello\\nmore\\n\"")]);
    assert_eq!(j.get_string("stdout"), "got hello\n");
    // No stdin: read sees end of input at once instead of waiting.
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("read x; echo \"rc=$?\"")), ("timeout_secs", "20")]);
    assert_eq!(j.get_string("stdout"), "rc=1\n");
    assert!(!j.get_boolean("timed_out"));
}

#[cfg(unix)]
#[test]
fn x10_temp_script_file_is_always_removed() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("echo \"$0\""))]);
    let file = j.get_string("stdout").trim().to_string();
    assert!(file.ends_with("script.sh"), "{}", file);
    assert!(!std::path::Path::new(&file).exists(), "{} is still there after success", file);
    assert_eq!(tmp_entries(&inst), 0);
    ran(&mut c, &[("shell", "\"sh\""), ("script", &js("exit 9"))]);
    assert_eq!(tmp_entries(&inst), 0, "after failure");
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js("sleep 30")), ("timeout_secs", "1")]);
    assert!(j.get_boolean("timed_out"));
    assert_eq!(tmp_entries(&inst), 0, "after timeout");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(inst.data_dir().join("tmp")).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }
}

#[cfg(unix)]
#[test]
fn x11_cancel_kills_the_running_tree() {
    let inst = Instance::start();
    let mut runner = inst.login_admin();
    let t = std::thread::spawn(move || {
        let j = runner.exec_cmd("automations", "scripts", "run",
            &args(&[("shell", "\"sh\""), ("script", &js("echo $$; sleep 30 & sleep 30; wait")), ("run_id", "\"r11\""), ("step_id", "\"s11\""), ("timeout_secs", "25")])).json();
        j
    });
    let mut c = inst.login_admin();
    let mut n = 0;
    let deadline = Instant::now() + Duration::from_secs(15);
    while n == 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        let r = c.exec_cmd("automations", "scripts", "cancel", r#"{"run_id":"r11","step_id":"s11"}"#).json();
        assert_eq!(r.get_string("status"), "ok", "{}", r.to_string());
        n = r.get_int("cancelled");
    }
    assert_eq!(n, 1, "the step was never seen running");
    let j = t.join().unwrap();
    assert_eq!(j.get_string("status"), "ok", "{}", j.to_string());
    assert!(j.get_boolean("cancelled"));
    assert!(!j.get_boolean("timed_out"));
    assert!(!j.get_boolean("ok"));
    let pgid = first_pid(&j.get_string("stdout"));
    assert!(!group_alive(pgid), "process group {} survived the cancel", pgid);
    // Nothing is running any more.
    let r = c.exec_cmd("automations", "scripts", "cancel", r#"{"run_id":"r11","step_id":null}"#).json();
    assert_eq!(r.get_int("cancelled"), 0);
}

#[test]
fn x12_in_store_checks_pass() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = c.exec_cmd("automations", "scripts", "test_scripts", "{}").json();
    assert_eq!(j.get_string("status"), "ok", "{}", j.to_string());
    assert!(j.get_boolean("all_ok"), "{}", j.to_string());
    assert!(j.get_array("checks").len() >= 10);
}

#[test]
fn x13_admins_only() {
    let inst = Instance::start();
    let calls: [(&str, String); 4] = [
        ("run", args(&[("shell", "\"none\""), ("argv", r#"["echo","x"]"#)])),
        ("shells", "{}".to_string()),
        ("cancel", r#"{"run_id":"r","step_id":null}"#.to_string()),
        ("test_scripts", "{}".to_string()),
    ];
    for (cmd, a) in calls.iter() {
        for mut c in [inst.login_user(), inst.client()] {
            let j = c.exec_cmd("automations", "scripts", cmd, a).json();
            assert_eq!(j.get_string("status"), "err", "{} must be refused: {}", cmd, j.to_string());
            assert!(j.get_string("msg").contains("UNAUTHORIZED"), "{}: {}", cmd, j.to_string());
        }
    }
}

#[test]
fn x14_shells_lists_this_machine() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = c.exec_cmd("automations", "scripts", "shells", "{}").json();
    assert_eq!(j.get_string("status"), "ok", "{}", j.to_string());
    assert_eq!(j.get_string("os"), std::env::consts::OS);
    assert!(!j.get_string("machine").is_empty());
    let shells = j.get_array("shells");
    let names: Vec<String> = (0..shells.len()).map(|i| shells.get_object(i).get_string("name")).collect();
    let want = if cfg!(windows) { "powershell" } else { "sh" };
    let i = names.iter().position(|n| n == want).unwrap_or_else(|| panic!("{} missing from {:?}", want, names));
    assert!(!shells.get_object(i).get_string("path").is_empty());
    assert_eq!(j.get_string("default"), want);
    // Every shell is either listed or missing.
    assert_eq!(names.len() + j.get_array("missing").len(), if cfg!(windows) { 7 } else { 6 });
}

/// Events for `run` on an already subscribed socket, until one has `until` in it.
fn events_until(ws: &mut WebSocket, run: &str, until: &str) -> Vec<String> {
    let mut seen = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let t = ws.recv_text();
        if t.contains("step_output") && t.contains(&format!("\"run\":\"{}\"", run)) {
            let end = t.contains(until);
            seen.push(t);
            if end {
                break;
            }
        }
    }
    seen
}

#[cfg(unix)]
#[test]
fn x15_a_secret_written_in_two_halves_is_never_seen() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let mut ws = c.websocket();
    ws.send_text(r#"sub {"app":"automations","event":"step_output"}"#);
    std::thread::sleep(Duration::from_millis(300));
    // Each half is written on its own, with a pause between: the reads see them apart.
    let script = "printf 'out1 Tr0ub'; printf 'err1 Tr0ub' >&2; sleep 1.2; \
                  printf '@dor 3x\\n'; printf '@dor 3x\\n' >&2; sleep 2.5; echo done";
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js(script)), ("redact", r#"["Tr0ub@dor 3x"]"#),
                          ("run_id", "\"r15\""), ("step_id", "\"s15\""), ("automation_id", "\"a15\"")]);
    assert_eq!(j.get_string("stdout"), "out1 ••••\ndone\n");
    assert_eq!(j.get_string("stderr"), "err1 ••••\n");
    let log = fs::read_to_string(inst.data_dir().join("runs/a15/r15/s15.log")).unwrap();
    let mut lines: Vec<&str> = log.lines().collect();
    lines.sort();
    assert_eq!(lines, vec!["[stderr] err1 ••••", "done", "out1 ••••"], "log: {:?}", log);
    let events = events_until(&mut ws, "r15", "done");
    assert!(events.len() >= 2, "expected events during the pauses and at the end: {:?}", events);
    for text in [j.get_string("stdout"), j.get_string("stderr"), log.clone()].iter().chain(events.iter()) {
        for part in ["Tr0ub", "@dor", "3x"] {
            assert!(!text.contains(part), "{:?} leaked in {:?}", part, text);
        }
    }
}

#[cfg(unix)]
#[test]
fn x16_log_lines_stay_whole_when_both_streams_are_busy() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let a = "a".repeat(80);
    let b = "b".repeat(80);
    let script = format!(
        "awk 'BEGIN{{for(i=0;i<20000;i++) print \"o \" i \" {a}\"}}' & awk 'BEGIN{{for(i=0;i<20000;i++) print \"e \" i \" {b}\"}}' >&2; wait",
        a = a, b = b
    );
    let j = ran(&mut c, &[("shell", "\"sh\""), ("script", &js(&script)), ("run_id", "\"r16\""), ("step_id", "\"s16\""), ("automation_id", "\"a16\"")]);
    assert!(j.get_boolean("ok"), "{}", j.get_string("stderr"));
    let log = fs::read_to_string(inst.data_dir().join("runs/a16/r16/s16.log")).unwrap();
    let (mut outs, mut errs) = (vec![false; 20000], vec![false; 20000]);
    for line in log.lines() {
        let (seen, rest, fill) = if let Some(r) = line.strip_prefix("[stderr] e ") {
            (&mut errs, r, &b)
        } else if let Some(r) = line.strip_prefix("o ") {
            (&mut outs, r, &a)
        } else {
            panic!("a broken log line: {:?}", line);
        };
        let (n, tail) = rest.split_once(' ').unwrap_or_else(|| panic!("a broken log line: {:?}", line));
        assert_eq!(tail, fill.as_str(), "a broken log line: {:?}", line);
        let i: usize = n.parse().unwrap_or_else(|_| panic!("a broken log line: {:?}", line));
        assert!(!seen[i], "line {:?} twice", line);
        seen[i] = true;
    }
    assert!(outs.iter().all(|x| *x) && errs.iter().all(|x| *x), "lines are missing from the log");
}
