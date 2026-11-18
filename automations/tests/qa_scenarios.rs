//! QA end-to-end scenarios (6-QA Phase 2), local fakes only.
//!
//! Q1 nightly sysadmin: a schedule runs a `sh` script that writes a file
//!    and prints a secret from its environment, then an HTTP step posts to
//!    a local fake chat webhook whose path is another secret.
//! Q3 an event trigger with `match` (stand-in for camera/motion_begin).
//! Q4 an MCP step, then the tool's schema changes under the server: the
//!    next run is refused with the "changed since" sentence, and saving the
//!    step again with the new fingerprint fixes it.
//! Q6 restart during a long script: the run ends `failed` with the boot
//!    message and the schedules are armed again.
//! Q0 every in-store test_* command the store holds passes (found by name,
//!    so a new one is covered without editing this file).
//!
//! Q2 (peers) is tests/qa_peers.rs. Q5 (connector) waits for session 5.
//! Known failures are separate `#[ignore]` tests named `bug_*`, each with
//! the finding in its reason; `cargo test -- --ignored bug_` reproduces
//! them.

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::{json, Value};
use std::fs;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------- Q0

#[test]
fn q0_every_in_store_test_command_passes() {
    let inst = start();
    let mut admin = inst.login_admin();
    let controls = store_record(LIB, "controls").get_object("data").get_array("list");
    let mut ran = Vec::new();
    for c in controls.objects() {
        let c = c.object();
        let ctl = c.get_string("name");
        let cmds = store_record(LIB, &c.get_string("id")).get_object("data").get_array("cmd");
        for x in cmds.objects() {
            let cmd = x.object().get_string("name");
            if !cmd.starts_with("test_") {
                continue;
            }
            let r = admin.exec_cmd(LIB, &ctl, &cmd, "{}");
            let j = json_of(&r);
            assert_eq!(j["status"], json!("ok"), "{}.{}: {}", ctl, cmd, r.text());
            assert_eq!(j["all_ok"], json!(true), "{}.{}: {}", ctl, cmd, r.text());
            let checks = j["checks"].as_array().unwrap_or_else(|| panic!("{}.{} has no checks: {}", ctl, cmd, r.text()));
            assert!(!checks.is_empty(), "{}.{}", ctl, cmd);
            let failed: Vec<&Value> = checks.iter().filter(|c| c["level"] == json!("fail") || c["ok"] == json!(false)).collect();
            assert!(failed.is_empty(), "{}.{}: {:?}", ctl, cmd, failed);
            ran.push(format!("{}.{} ({})", ctl, cmd, checks.len()));
        }
    }
    // The eight the integration branch has; more is fine.
    assert!(ran.len() >= 8, "only {:?}", ran);
    eprintln!("in-store tests: {}", ran.join(", "));
}

// ---------------------------------------------------------------- Q1

struct Q1 {
    inst: Instance,
    admin: Client,
    chat: FakeChat,
    token: String,
    hook: String,
    aid: String,
    rid: String,
}

/// Runs Q1 up to the end of the first scheduled run.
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

#[test]
fn q1_schedule_script_and_chat_webhook_keep_the_secrets_out() {
    let mut q = q1_setup();
    let run = wait(&mut q.admin, &q.rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(run.get_object("trigger").get_string("kind"), "schedule");

    // The script ran in its working folder and wrote its file.
    let written: Vec<_> = all_files(&q.inst.data_dir()).into_iter().filter(|p| p.ends_with("q1-backup.txt")).collect();
    assert_eq!(written.len(), 1, "{:?}", written);
    assert_eq!(fs::read_to_string(&written[0]).unwrap(), "backup ok\n");

    // The fake chat got one post, at the secret path, with the text.
    let got = q.chat.requests();
    assert_eq!(got.len(), 1, "one post: {:?}", got);
    let request_line = got[0].0.lines().next().unwrap_or("").to_string();
    assert_eq!(request_line, format!("POST /services/{} HTTP/1.1", q.hook), "the URL path carries the hook secret");
    let body: Value = serde_json::from_slice(&got[0].1).expect("JSON body");
    let text = body["text"].as_str().unwrap();
    assert!(text.starts_with("Backup done in ") && text.contains("wrote backup ok"), "{}", text);
    // The script printed its secret; what left the script is masked.
    assert!(forms_in(text, &q.token).is_empty(), "the chat text holds the token");
    assert!(text.contains("token=••••"), "{}", text);

    // Run history: inputs show the template's name, never a value.
    let record = run_text(&mut q.admin, &q.rid);
    for v in [&q.token, &q.hook] {
        assert!(forms_in(&record, v).is_empty(), "the run record holds a secret: {:?}", forms_in(&record, v));
    }
    assert_eq!(step(&run, 0).get_object("input").get_object("env").get_string("Q1_TOKEN"), "••••(q1_token)");
    let url = step(&run, 1).get_object("input").get_string("url");
    assert!(url.ends_with("/services/••••(q1_hook)"), "{}", url);

    // The step log has the output, masked.
    let log_path = q.inst.data_dir().join("runs").join(&q.aid).join(&q.rid).join("s1.log");
    let log = fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("wrote backup ok") && log.contains("token=••••"), "{}", log);
    let via_cmd = q.admin.exec_cmd("automations", "runs", "log",
        &json!({"run": q.rid, "step": "s1", "offset": null, "limit": null}).to_string()).text();
    assert!(via_cmd.contains("token=••••"), "{}", via_cmd);

    // Nothing anywhere in the instance holds either value in any form.
    for v in [&q.token, &q.hook] {
        let l = leaks(&q.inst.dir, v);
        assert!(l.is_empty(), "files holding a secret: {:?}", l);
    }
}

/// 00-COMMON 4.5 and 6-QA Q1: masked secrets read `••••(name)` in run
/// history and in the `.log`. Script output is masked as a bare `••••`
/// (the runner gets values without names).
#[test]
#[ignore = "QA finding F1: script output and .log mask secrets as •••• without the (name) that 00-COMMON 4.5 and 6-QA Q1 require"]
fn bug_f1_script_output_names_the_masked_secret() {
    let mut q = q1_setup();
    let run = wait(&mut q.admin, &q.rid);
    let stdout = step(&run, 0).get_object("output").get_string("stdout");
    assert!(stdout.contains("token=••••(q1_token)"), "run record stdout: {}", stdout);
    let log = fs::read_to_string(q.inst.data_dir().join("runs").join(&q.aid).join(&q.rid).join("s1.log")).unwrap();
    assert!(log.contains("token=••••(q1_token)"), ".log: {}", log);
}

// ---------------------------------------------------------------- Q3

#[test]
fn q3_an_event_with_match_starts_only_matching_runs() {
    let inst = start();
    let mut admin = inst.login_admin();
    let echo = json!({"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
        "params": {"value": "{{trigger.data.zone}}"}}});
    // "Motion at the front door": the stand-in for camera/motion_begin.
    let front = save(&mut admin, &json!({"name": "Front door motion",
        "trigger": {"kind": "event", "app": "automations_test", "event": "ping",
                    "match": {"camera": "front", "kind": "motion_begin"}},
        "steps": [echo]}));
    // Same event, no match: counts every event, so we know each was handled.
    let all = save(&mut admin, &json!({"name": "Every ping",
        "trigger": {"kind": "event", "app": "automations_test", "event": "ping"}, "steps": [echo]}));
    // Same event name on another app: never fired here.
    let camera = save(&mut admin, &json!({"name": "Real camera",
        "trigger": {"kind": "event", "app": "camera", "event": "motion_begin"}, "steps": [echo]}));

    let mut sent = 0;
    let mut ping = |c: &mut Client, d: Value| {
        ok(&c.exec_cmd("automations", "test", "ping", &json!({"data": d}).to_string()));
        sent += 1;
        wait_runs(c, &all, sent);
    };
    ping(&mut admin, json!({"camera": "front", "kind": "motion_begin", "zone": "porch"}));
    let rs = wait_runs(&mut admin, &front, 1);
    let run = wait(&mut admin, &rs[0].get_string("id"));
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(run.get_object("trigger").get_string("kind"), "event");
    assert_eq!(step(&run, 0).get_object("output").get_object("data").get_string("value"), "porch");

    // Non-matching: another camera, another kind, a key missing, a value
    // of another type.
    ping(&mut admin, json!({"camera": "back", "kind": "motion_begin", "zone": "yard"}));
    ping(&mut admin, json!({"camera": "front", "kind": "motion_end", "zone": "porch"}));
    ping(&mut admin, json!({"kind": "motion_begin", "zone": "porch"}));
    ping(&mut admin, json!({"camera": ["front"], "kind": "motion_begin", "zone": "porch"}));
    // Extra keys don't matter.
    ping(&mut admin, json!({"camera": "front", "kind": "motion_begin", "zone": "drive", "extra": 1}));
    let rs = wait_runs(&mut admin, &front, 2);
    assert_eq!(rs.len(), 2, "only the two matching events started runs");
    let newest = wait(&mut admin, &rs[0].get_string("id"));
    assert_eq!(step(&newest, 0).get_object("output").get_object("data").get_string("value"), "drive");

    // Disabled: the event no longer starts it.
    set_enabled(&mut admin, &front, false);
    ping(&mut admin, json!({"camera": "front", "kind": "motion_begin", "zone": "porch"}));
    assert_eq!(runs_of(&mut admin, &front).len(), 2);
    assert_eq!(runs_of(&mut admin, &camera).len(), 0, "another app's event never fires it");
}

// ---------------------------------------------------------------- Q4

fn mcp(c: &mut Client, cmd: &str, args: Value) -> Value {
    let r = c.exec_cmd("automations", "mcp", cmd, &args.to_string());
    let v = json_of(&r);
    assert_eq!(v["status"], json!("ok"), "{}", r.text());
    v
}

fn echo_fingerprint(c: &mut Client, server: &str) -> String {
    let tools = mcp(c, "tools", json!({"server": server, "refresh": true}));
    let echo = tools["tools"].as_array().unwrap().iter().find(|t| t["name"] == json!("echo")).expect("echo").clone();
    echo["fingerprint"].as_str().unwrap().to_string()
}

#[test]
fn q4_mcp_step_then_a_changed_tool_is_refused_until_saved_again() {
    let inst = start();
    let mut admin = inst.login_admin();
    let key = secret_value();
    vault_set(&mut admin, "q4_key", &key);
    let v2 = inst.dir.join("tmp").join("echo-v2");
    let added = mcp(&mut admin, "add_server", json!({"server": {"name": "Fake", "transport": "stdio",
        "command": fake_mcp_bin().to_string_lossy(), "args": ["stdio", "--echo-v2-file", v2.to_string_lossy()]},
        "nn_sessionid": ""}));
    let server = added["id"].as_str().unwrap().to_string();
    let fp1 = echo_fingerprint(&mut admin, &server);

    let automation = |id: Option<&str>, fp: &str| {
        let mut a = json!({"name": "Ask the tool", "steps": [
            {"id": "s1", "kind": "mcp", "params": {"server": server, "tool": "echo",
                "args": {"message": "zone {{trigger.data.zone}}", "count": "{{trigger.data.n}}"}, "fingerprint": fp}},
            {"id": "s2", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
                "params": {"value": "{{steps.s1.output.structured.message}} / {{secret:q4_key}}"}}}]});
        if let Some(id) = id {
            a["id"] = json!(id);
        }
        a
    };
    let aid = save(&mut admin, &automation(None, &fp1));
    let rid = run_now(&mut admin, &aid, r#"{"zone":"porch","n":3}"#);
    let run = wait(&mut admin, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    // Templated args reached the tool with their JSON types.
    let s1 = step(&run, 0).get_object("output").get_object("structured");
    assert_eq!(s1.get_string("message"), "zone porch");
    assert_eq!(s1.get_int("count"), 3);
    // The next step used the tool's output; the secret it added is masked.
    assert_eq!(step(&run, 1).get_object("output").get_object("data").get_string("value"), "zone porch / ••••(q4_key)");

    // The tool changes under the running server.
    fs::write(&v2, "on").unwrap();
    let rid = run_now(&mut admin, &aid, r#"{"zone":"porch","n":3}"#);
    let run = wait(&mut admin, &rid);
    assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
    let e = step(&run, 0).get_string("error");
    assert!(e.contains("echo") && e.contains("changed since this automation was saved"), "{}", e);
    assert_eq!(step(&run, 1).get_string("status"), "skipped");

    // Saving the step again against the new tool (what the editor does)
    // fixes it.
    let fp2 = echo_fingerprint(&mut admin, &server);
    assert_ne!(fp1, fp2, "the schema change changes the fingerprint");
    assert_eq!(save(&mut admin, &automation(Some(&aid), &fp2)), aid);
    let rid = run_now(&mut admin, &aid, r#"{"zone":"yard","n":4}"#);
    let run = wait(&mut admin, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(step(&run, 0).get_object("output").get_object("structured").get_string("message"), "zone yard");

    let l = leaks(&inst.dir, &key);
    assert!(l.is_empty(), "files holding the secret: {:?}", l);
}

// ---------------------------------------------------------------- Q6

/// Starts Q6's long run; returns (instance, hourly automation, its next_run,
/// ticking automation, run id, script process group).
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

#[cfg(unix)]
#[test]
fn q6_restart_during_a_long_script_fails_the_run_and_rearms() {
    let (mut inst, hourly, next, tick, rid, pgid) = q6_setup();
    let _cleanup = GroupGuard(pgid);
    inst.restart();
    let mut admin = inst.login_admin();
    let mut run = get_run(&mut admin, &rid);
    wait_until("init to mark the run", 30, || {
        run = get_run(&mut admin, &rid);
        run.get_string("status") != "running"
    });
    assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
    assert_eq!(run.get_string("error"), "Newbound stopped during this run.");
    assert_eq!(step(&run, 0).get_string("status"), "failed");
    assert!(!run.get_property("finished").is_null(), "the run has an end time");
    // Re-armed: the hourly schedule for the same time, and a ticking one
    // fires again after the restart.
    let after = list_row(&mut admin, &hourly).get_property("next_run");
    assert!(after.is_int() && after.int() == next, "hourly re-armed for the same time: {} vs {:?}", next, after);
    let before = runs_of(&mut admin, &tick).len();
    wait_runs(&mut admin, &tick, before + 1);
    assert!(inst.log().contains("1 interrupted run(s) marked failed"), "{}", inst.log());
}

/// 6-QA Q6: after the restart no process of the interrupted script is
/// left. Each script runs in its own process group (so cancel can kill the
/// tree); when the instance dies nothing kills that group, and boot does
/// not either.
#[cfg(unix)]
#[test]
#[ignore = "QA finding F2: a script running when the instance stops keeps running after the restart (orphan process group)"]
fn bug_f2_restart_leaves_no_orphan_script() {
    let (mut inst, _hourly, _next, _tick, rid, pgid) = q6_setup();
    let _cleanup = GroupGuard(pgid);
    inst.restart();
    let mut admin = inst.login_admin();
    wait_until("init to mark the run", 30, || get_run(&mut admin, &rid).get_string("status") == "failed");
    let end = Instant::now() + Duration::from_secs(15);
    while group_alive(pgid) {
        assert!(Instant::now() < end, "process group {} of the interrupted script is still alive 15 s after the restart", pgid);
        std::thread::sleep(Duration::from_millis(100));
    }
}
