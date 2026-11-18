//! The 6-QA findings fixed on `integration`, as passing tests.
//!
//! F1 and F2 are QA's `bug_f1` / `bug_f2` from tests/qa_scenarios.rs on the
//! `qa` branch (commit 74c4071), copied here without `#[ignore]` and with a
//! few more checks; their setup is copied unchanged. The helpers are QA's
//! tests/qa_support/mod.rs, copied as is.
//!
//! F1: masked secrets read ••••(name) in script output, the .log and the
//!     step_output events, not a bare ••••.
//! F2: a script running when Newbound stops is stopped at the next start
//!     (Unix: boot finds it through runtime/automations/procs and proves it
//!     is the step's before killing its group; Windows: the step's job
//!     object ends it when Newbound exits).
#![allow(dead_code)]

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::json;
use std::fs;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------- F1

struct Q1 {
    inst: Instance,
    admin: Client,
    chat: FakeChat,
    token: String,
    hook: String,
    aid: String,
    rid: String,
}

/// QA's q1_setup: runs Q1 up to the end of the first scheduled run.
fn q1_setup() -> Q1 {
    let inst = start_with(&[("automations_allow_seconds", "true")]);
    let mut admin = inst.login_admin();
    let token = secret_value();
    let hook = secret_value();
    vault_set(&mut admin, "q1_token", &token);
    vault_set(&mut admin, "q1_hook", &hook);
    let chat = FakeChat::start();
    let aid = save(&mut admin, &json!({
        "name": "Nightly backup",
        "trigger": {"kind": "schedule", "every": {"n": 2, "unit": "seconds"}},
        "steps": [
            {"id": "s1", "name": "Back up", "kind": "script", "params": {"shell": "sh",
                "script": "printf 'backup ok\\n' > q1-backup.txt\necho \"wrote $(cat q1-backup.txt)\"\necho \"token=$Q1_TOKEN\"",
                "env": {"Q1_TOKEN": "{{secret:q1_token}}"}}},
            {"id": "s2", "name": "Tell me", "kind": "http", "params": {"method": "POST",
                "url": format!("http://127.0.0.1:{}/services/{{{{secret:q1_hook}}}}", chat.port),
                "json": {"text": "Backup done in {{steps.s1.ms}} ms: {{steps.s1.output.stdout}}"}}}
        ]}));
    let rs = wait_runs(&mut admin, &aid, 1);
    // One run is enough: stop the clock before the next one.
    set_enabled(&mut admin, &aid, false);
    let rid = rs.last().unwrap().get_string("id");
    wait(&mut admin, &rid);
    Q1 { inst, admin, chat, token, hook, aid, rid }
}

/// 00-COMMON 4.5 and 6-QA Q1: masked secrets read `••••(name)` in run
/// history and in the `.log`.
#[test]
fn bug_f1_script_output_names_the_masked_secret() {
    let mut q = q1_setup();
    let run = wait(&mut q.admin, &q.rid);
    let stdout = step(&run, 0).get_object("output").get_string("stdout");
    assert!(stdout.contains("token=••••(q1_token)"), "run record stdout: {}", stdout);
    let log = fs::read_to_string(q.inst.data_dir().join("runs").join(&q.aid).join(&q.rid).join("s1.log")).unwrap();
    assert!(log.contains("token=••••(q1_token)"), ".log: {}", log);
    // What the HTTP step posted (the script's output) and its reply URL
    // name the masks too; no value anywhere.
    let got = q.chat.requests();
    let body: serde_json::Value = serde_json::from_slice(&got[0].1).expect("JSON body");
    assert!(body["text"].as_str().unwrap().contains("token=••••(q1_token)"), "{}", body);
    let url = step(&run, 1).get_object("output").get_string("url");
    assert!(url.ends_with("/services/••••(q1_hook)"), "{}", url);
    for v in [&q.token, &q.hook] {
        let l = leaks(&q.inst.dir, v);
        assert!(l.is_empty(), "files holding a secret: {:?}", l);
    }
}

// ---------------------------------------------------------------- F2

/// QA's q6_setup: starts Q6's long run; returns (instance, hourly
/// automation, its next_run, ticking automation, run id, script process
/// group).
#[cfg(unix)]
fn q6_setup() -> (Instance, String, i64, String, String, i32) {
    let inst = start_with(&[("automations_allow_seconds", "true")]);
    let mut admin = inst.login_admin();
    let hourly = save(&mut admin, &json!({"name": "Hourly long job",
        "trigger": {"kind": "schedule", "every": {"n": 1, "unit": "hours"}},
        "steps": [{"id": "s1", "kind": "script", "timeout_secs": 600,
            "params": {"shell": "sh", "script": "echo $$\nsleep 300 &\nsleep 300\necho never"}}]}));
    let next = list_row(&mut admin, &hourly).get_int("next_run");
    let rid = run_now(&mut admin, &hourly, "");
    let log = inst.data_dir().join("runs").join(&hourly).join(&rid).join("s1.log");
    let pgid = wait_first_line_number(&log, 30);
    assert!(group_alive(pgid), "the script is running");
    assert_eq!(get_run(&mut admin, &rid).get_string("status"), "running");
    // A second schedule that ticks every 3 s, to see a timer armed again
    // at boot actually fire.
    let tick = save(&mut admin, &json!({"name": "Tick",
        "trigger": {"kind": "schedule", "every": {"n": 3, "unit": "seconds"}},
        "steps": [{"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    (inst, hourly, next, tick, rid, pgid)
}

/// 6-QA Q6: after the restart no process of the interrupted script is
/// left, the step says so, and the process record is gone.
#[cfg(unix)]
#[test]
fn bug_f2_restart_leaves_no_orphan_script() {
    let (mut inst, _hourly, _next, _tick, rid, pgid) = q6_setup();
    let _cleanup = GroupGuard(pgid);
    let procs = inst.data_dir().join("procs");
    let recs: Vec<_> = all_files(&procs);
    assert_eq!(recs.len(), 1, "one process record while the script runs: {:?}", recs);
    let rec = fs::read_to_string(&recs[0]).unwrap();
    assert!(rec.contains(&format!("\"pid\":{}", pgid)) && rec.contains(&rid), "{}", rec);
    inst.restart();
    let mut admin = inst.login_admin();
    wait_until("init to mark the run", 30, || get_run(&mut admin, &rid).get_string("status") == "failed");
    let end = Instant::now() + Duration::from_secs(15);
    while group_alive(pgid) {
        assert!(Instant::now() < end, "process group {} of the interrupted script is still alive 15 s after the restart", pgid);
        std::thread::sleep(Duration::from_millis(100));
    }
    let run = get_run(&mut admin, &rid);
    assert_eq!(run.get_string("error"), "Newbound stopped during this run.");
    assert_eq!(step(&run, 0).get_string("error"),
        "Newbound stopped during this step; the processes it left running were stopped when Newbound started again.");
    assert!(all_files(&procs).is_empty(), "records left: {:?}", all_files(&procs));
    assert!(inst.log().contains("1 leftover script process group(s) found, 1 stopped"), "{}", inst.log());
}

/// A record whose process is no longer the step's (a reused pid) is never
/// acted on: boot leaves that process alone and only drops the record.
#[cfg(unix)]
#[test]
fn f2_a_reused_pid_is_left_alone() {
    let mut inst = start();
    // A process of this test, standing in for an unrelated program that got
    // the pid: its own group, so a wrong kill would end it.
    let mut other = {
        use std::os::unix::process::CommandExt;
        std::process::Command::new("sleep").arg("60").process_group(0).spawn().unwrap()
    };
    let pid = other.id() as i32;
    let _cleanup = GroupGuard(pid);
    let procs = inst.data_dir().join("procs");
    fs::create_dir_all(&procs).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    // Right pid and time, but the command line names another script; then
    // the right script path, but started long before this process.
    fs::write(procs.join("a.json"), json!({"pid": pid, "marker": "/nowhere/script.sh", "started": now,
        "server_pid": 1, "run_id": "r1", "step_id": "s1"}).to_string()).unwrap();
    fs::write(procs.join("b.json"), json!({"pid": pid, "marker": "sleep", "started": now - 3_600_000,
        "server_pid": 1, "run_id": "r2", "step_id": "s1"}).to_string()).unwrap();
    inst.restart();
    wait_until("boot to read the records", 30, || all_files(&procs).is_empty());
    assert!(other.try_wait().unwrap().is_none(), "the unrelated process was killed");
    assert!(group_alive(pid));
    let log = inst.log();
    assert!(log.contains("2 leftover script process group(s) found, 0 stopped"), "{}", log);
    assert!(log.contains(&format!("process group {} from a stopped run may still be running", pid)), "{}", log);
    let _ = other.kill();
    let _ = other.wait();
}

/// Windows: each script step runs in a job object created with
/// JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE whose only handle is Newbound's (not
/// inheritable), so when Newbound dies the OS closes the handle and ends
/// the step's processes. Not run on Linux; see the report.
#[cfg(windows)]
#[test]
fn f2_windows_job_ends_the_script_with_newbound() {
    let mut inst = start();
    let mut admin = inst.login_admin();
    let aid = save(&mut admin, &json!({"name": "Long", "steps": [{"id": "s1", "kind": "script", "timeout_secs": 600,
        "params": {"shell": "powershell", "script": "Write-Output $PID\nStart-Sleep -Seconds 300"}}]}));
    let rid = run_now(&mut admin, &aid, "");
    let log = inst.data_dir().join("runs").join(&aid).join(&rid).join("s1.log");
    let pid = wait_first_line_number(&log, 60);
    let alive = |pid: i32| {
        let out = std::process::Command::new("tasklist").args(["/FI", &format!("PID eq {}", pid), "/NH", "/FO", "CSV"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).contains(&format!("\"{}\"", pid))
    };
    assert!(alive(pid), "the script is running");
    inst.restart();
    wait_until("the job to end the script", 15, || !alive(pid));
    let mut admin = inst.login_admin();
    wait_until("init to mark the run", 30, || get_run(&mut admin, &rid).get_string("status") == "failed");
    assert!(all_files(&inst.data_dir().join("procs")).is_empty());
}
