//! The run executor and run history (1-FOUNDATION F5, F6): E01-E10.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::time::{Duration, Instant};

fn ok(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

fn save(c: &mut Client, json: &str) -> String {
    let r = c.call("automations", "save", &[("automation", json), ("regenerate_token", "false")]);
    ok(&r).get_object("data").get_string("id")
}

/// Starts a run through engine.run and returns its id.
fn start(c: &mut Client, aid: &str, data: &str) -> String {
    let args = format!(r#"{{"automation":"{}","trigger_kind":"manual","trigger_data":{},"by":null}}"#, aid, data);
    let r = c.exec_cmd("automations", "engine", "run", &args);
    ok(&r).get_object("data").get_string("id")
}

fn get_run(c: &mut Client, rid: &str) -> DataObject {
    ok(&c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid))).get_object("data")
}

/// Polls until the run has ended (not running or queued).
fn wait(c: &mut Client, rid: &str) -> DataObject {
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        let r = get_run(c, rid);
        let st = r.get_string("status");
        if st != "running" && st != "queued" {
            return r;
        }
        assert!(Instant::now() < end, "run {} did not end: {}", rid, r.to_string());
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Starts a run and waits for it to end.
fn run_it(c: &mut Client, aid: &str, data: &str) -> DataObject {
    let rid = start(c, aid, data);
    wait(c, &rid)
}

fn step(run: &DataObject, i: usize) -> DataObject {
    run.get_array("steps").get_object(i)
}

fn cmd_step(id: &str, lib: &str, ctl: &str, cmd: &str, params: &str, extra: &str) -> String {
    format!(r#"{{"id":"{}","kind":"command"{},"params":{{"lib":"{}","ctl":"{}","cmd":"{}","params":{}}}}}"#,
            id, extra, lib, ctl, cmd, params)
}

fn automation(name: &str, steps: &[String]) -> String {
    format!(r#"{{"name":"{}","steps":[{}]}}"#, name, steps.join(","))
}

#[test]
fn e01_two_command_steps_pass_a_value_along() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Two", &[
        cmd_step("s1", "app", "app", "deviceid", "{}", ""),
        cmd_step("s2", "automations", "test", "echo", r#"{"value":"device {{steps.s1.output.msg}}"}"#, ""),
    ]));
    let run = run_it(&mut admin, &a, r#"{"n":1}"#);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    let device = step(&run, 0).get_object("output").get_string("msg");
    assert!(!device.is_empty());
    let s2 = step(&run, 1);
    assert_eq!(s2.get_string("status"), "ok");
    assert_eq!(s2.get_object("input").get_object("params").get_string("value"), format!("device {}", device));
    assert_eq!(s2.get_object("output").get_object("data").get_string("value"), format!("device {}", device));
    assert_eq!(run.get_object("trigger").get_object("data").get_int("n"), 1);
    assert_eq!(run.get_string("by"), "admin");
    assert!(run.get_int("finished") >= run.get_int("started"));
}

#[test]
fn e02_a_failing_step_fails_the_run_and_skips_the_rest() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Fails", &[
        cmd_step("s1", "automations", "test", "fail", r#"{"msg":"The disk is full."}"#, ""),
        cmd_step("s2", "automations", "test", "echo", r#"{"value":1}"#, ""),
    ]));
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(step(&run, 0).get_string("status"), "failed");
    assert_eq!(step(&run, 0).get_string("error"), "The disk is full.");
    assert_eq!(step(&run, 1).get_string("status"), "skipped");
    assert!(run.get_string("error").contains("Step 1 (s1): The disk is full."), "{}", run.to_string());
}

#[test]
fn e03_continue_on_error_runs_the_rest_but_the_run_still_failed() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Goes on", &[
        cmd_step("s1", "automations", "test", "fail", "{}", r#","continue_on_error":true"#),
        cmd_step("s2", "automations", "test", "echo", r#"{"value":"{{steps.s1.ok}}"}"#, ""),
    ]));
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(step(&run, 1).get_string("status"), "ok");
    assert!(!step(&run, 1).get_object("output").get_object("data").get_boolean("value"));
}

#[test]
fn e04_a_false_condition_stops_the_run_as_ok() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &format!(r#"{{"name":"Stops","steps":[{},
        {{"id":"s2","kind":"condition","when":"{{{{steps.s1.output.data.value}}}}"}},{}]}}"#,
        cmd_step("s1", "automations", "test", "echo", r#"{"value":false}"#, ""),
        cmd_step("s3", "automations", "test", "echo", r#"{"value":1}"#, "")));
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(run.get_string("note"), "Stopped by condition.");
    assert_eq!(step(&run, 1).get_string("status"), "ok");
    assert_eq!(step(&run, 2).get_string("status"), "skipped");
    assert!(step(&run, 2).get_string("error").contains("stopped by condition"));

    // A step's own `when` skips just that step.
    let b = save(&mut admin, &automation("Skips one", &[
        cmd_step("s1", "automations", "test", "echo", r#"{"value":1}"#, r#","when":"false""#),
        cmd_step("s2", "automations", "test", "echo", r#"{"value":2}"#, ""),
    ]));
    let run = run_it(&mut admin, &b, "{}");
    assert_eq!(run.get_string("status"), "ok");
    assert_eq!(step(&run, 0).get_string("status"), "skipped");
    assert_eq!(step(&run, 1).get_string("status"), "ok");
}

#[test]
fn e05_a_run_has_only_its_owners_permissions() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let set_groups = |c: &mut Client, groups: &str| {
        let r = c.call("security", "setuser", &[
            ("id", USER), ("displayname", "Test User"), ("password", &inst.user_password),
            ("groups", groups)]);
        ok(&r);
    };
    set_groups(&mut admin, r#"["admin"]"#);
    let mut user = inst.login_user();
    let a = save(&mut user, &automation("Mine", &[cmd_step("s1", "dev", "code", "list_libraries", "{}", "")]));
    assert_eq!(ok(&admin.call("automations", "get", &[("id", &a)])).get_object("data").get_string("owner"), USER);
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "ok", "as an admin the owner may: {}", run.to_string());

    set_groups(&mut admin, &format!(r#"["{}"]"#, USER_GROUP));
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "failed");
    let e = step(&run, 0).get_string("error");
    assert!(e.contains("tester may not run dev.code.list_libraries"), "{}", e);
    // Started by an admin, it still ran as its owner.
    assert_eq!(run.get_string("by"), "admin");
}

#[test]
fn e06_a_step_timeout_fails_the_step_without_stalling_the_run() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Slow", &[
        cmd_step("s1", "automations", "test", "sleep", r#"{"ms":30000}"#, r#","timeout_secs":1,"continue_on_error":true"#),
        cmd_step("s2", "automations", "test", "echo", r#"{"value":"after"}"#, ""),
    ]));
    let t0 = Instant::now();
    let run = run_it(&mut admin, &a, "{}");
    assert!(t0.elapsed() < Duration::from_secs(25), "the run waited for the sleeping command");
    assert_eq!(step(&run, 0).get_string("status"), "failed");
    assert_eq!(step(&run, 0).get_string("error"), "Timed out after 1 s.");
    assert_eq!(step(&run, 1).get_string("status"), "ok");
}

#[test]
fn e07_retries_with_backoff() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Flaky", &[
        cmd_step("s1", "automations", "test", "flaky", r#"{"key":"e07a","fail_times":10}"#, r#","retries":2"#),
    ]));
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(step(&run, 0).get_int("attempt"), 3);
    // Backoff 2 s then 4 s.
    assert!(step(&run, 0).get_int("ms") >= 6000, "{}", step(&run, 0).to_string());

    let b = save(&mut admin, &automation("Recovers", &[
        cmd_step("s1", "automations", "test", "flaky", r#"{"key":"e07b","fail_times":1}"#, r#","retries":2"#),
    ]));
    let run = run_it(&mut admin, &b, "{}");
    assert_eq!(run.get_string("status"), "ok");
    assert_eq!(step(&run, 0).get_int("attempt"), 2);
}

#[test]
fn e08_big_output_is_truncated_with_a_note() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Big", &[
        cmd_step("s1", "automations", "test", "big", r#"{"bytes":200000}"#, ""),
        cmd_step("s2", "automations", "test", "echo", r#"{"value":"{{steps.s1.ms}}"}"#, ""),
    ]));
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "ok");
    let out = step(&run, 0).get_object("output");
    assert!(out.get_boolean("truncated"));
    assert!(out.get_string("text").len() <= 64 * 1024);
    let note = out.get_string("note");
    assert!(note.starts_with("… ") && note.ends_with(" bytes more"), "{}", note);
}

#[test]
fn e09_paging_and_prune() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Many", &[cmd_step("s1", "automations", "test", "echo", r#"{"value":1}"#, "")]));
    let mut ids = Vec::new();
    for _ in 0..5 {
        let rid = start(&mut admin, &a, "{}");
        wait(&mut admin, &rid);
        ids.push(rid);
        std::thread::sleep(Duration::from_millis(5));
    }
    ids.reverse(); // newest first
    let page = |c: &mut Client, before: &str| -> (Vec<String>, String) {
        let args = format!(r#"{{"automation":"{}","status":null,"limit":2,"before":{}}}"#, a, before);
        let j = ok(&c.exec_cmd("automations", "runs", "list", &args));
        let rows = j.get_array("data");
        let got = (0..rows.len()).map(|i| rows.get_object(i).get_string("id")).collect();
        let next = if j.get_property("next_before").is_null() { String::new() } else { j.get_int("next_before").to_string() };
        (got, next)
    };
    let (p1, n1) = page(&mut admin, "null");
    let (p2, n2) = page(&mut admin, &n1);
    let (p3, n3) = page(&mut admin, &n2);
    assert_eq!([p1, p2, p3].concat(), ids);
    assert!(n3.is_empty());

    let r = ok(&admin.exec_cmd("automations", "runs", "settings", r#"{"keep_runs":3}"#));
    assert_eq!(r.get_object("data").get_int("keep_runs"), 3);
    let r = ok(&admin.exec_cmd("automations", "runs", "prune", r#"{"automation":null}"#));
    assert_eq!(r.get_object("data").get_int("removed"), 2);
    let (all, _) = {
        let j = ok(&admin.exec_cmd("automations", "runs", "list", &format!(r#"{{"automation":"{}","status":null,"limit":100,"before":null}}"#, a)));
        let rows = j.get_array("data");
        ((0..rows.len()).map(|i| rows.get_object(i).get_string("id")).collect::<Vec<_>>(), ())
    };
    assert_eq!(all, ids[..3].to_vec());
    // Pruning also happens after each run.
    run_it(&mut admin, &a, "{}");
    let j = ok(&admin.exec_cmd("automations", "runs", "list", &format!(r#"{{"automation":"{}","status":null,"limit":100,"before":null}}"#, a)));
    assert_eq!(j.get_array("data").len(), 3);
    // Bad settings are refused.
    let r = admin.exec_cmd("automations", "runs", "settings", r#"{"keep_runs":0}"#);
    assert_eq!(r.json().get_string("status"), "err");
}

#[test]
fn e10_retry_links_the_new_run() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Again", &[cmd_step("s1", "automations", "test", "echo", r#"{"value":"{{trigger.data.n}}"}"#, "")]));
    let first = run_it(&mut admin, &a, r#"{"n":42}"#);
    let r = ok(&admin.exec_cmd("automations", "runs", "retry", &format!(r#"{{"run":"{}"}}"#, first.get_string("id"))));
    let rid = r.get_object("data").get_string("id");
    assert_ne!(rid, first.get_string("id"));
    let second = wait(&mut admin, &rid);
    assert_eq!(second.get_string("retry_of"), first.get_string("id"));
    assert_eq!(second.get_string("by"), "admin");
    assert_eq!(step(&second, 0).get_object("output").get_object("data").get_int("value"), 42);
    // A run can be deleted once it has ended.
    ok(&admin.exec_cmd("automations", "runs", "delete", &format!(r#"{{"run":"{}"}}"#, first.get_string("id"))));
    let r = admin.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, first.get_string("id")));
    assert_eq!(r.json().get_string("status"), "err");
}

#[test]
fn bad_templates_and_missing_commands_are_refused_at_save() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let r = admin.call("automations", "save", &[("automation", &automation("Bad", &[
        cmd_step("s1", "automations", "test", "echo", r#"{"value":"{{steps.s2.ok}}"}"#, ""),
        cmd_step("s2", "app", "app", "nosuchcommand", "{}", ""),
    ])), ("regenerate_token", "false")]);
    let j = r.json();
    assert_eq!(j.get_string("status"), "err");
    let msg = j.get_string("msg");
    assert!(msg.contains("Step 1 (s1)") && msg.contains("later"), "{}", msg);
    assert!(msg.contains("Step 2 (s2): there is no command app.app.nosuchcommand"), "{}", msg);
    assert_eq!(j.get_array("problems").len(), 2);
    let c = ok(&admin.exec_cmd("automations", "engine", "check", r#"{"automation":{"name":"x","steps":[{"id":"s1","kind":"script"}]}}"#));
    assert!(!c.get_object("data").get_boolean("valid"));
    // argv is only for shell none; with a shell it would be ignored, so it
    // is refused with a sentence (6-QA finding a).
    let r = admin.call("automations", "save", &[("automation", r#"{"name":"Both","steps":[{"id":"s1","kind":"script","params":{"shell":"sh","script":"echo hi","argv":["ls","-l"]}}]}"#), ("regenerate_token", "false")]);
    let j = r.json();
    assert_eq!(j.get_string("status"), "err", "{}", r.text());
    assert!(j.get_string("msg").contains("Step 1 (s1): argv is only for shell none."), "{}", r.text());
    let none = r#"{"automation":{"name":"x","steps":[{"id":"s1","kind":"script","params":{"shell":"none","argv":["ls","-l"]}}]}}"#;
    assert!(ok(&admin.exec_cmd("automations", "engine", "check", none)).get_object("data").get_boolean("valid"));
}

/// E11: a failed run raises a Newbound alert ("automations.failed", mraiser/newbound#76),
/// pointing at the run; a test run raises none. An older Newbound has no app.alerts:
/// nothing to check there.
#[test]
fn e11_a_failed_run_raises_an_alert_but_a_watched_run_does_not() {
    let inst = Instance::start();
    if !inst.dir.join("data").join("app").join("_ASSETS").join("alerts-sw.js").is_file() {
        eprintln!("e11: this Newbound has no Alerts; nothing to check");
        return;
    }
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &automation("Nightly backup", &[
        cmd_step("s1", "automations", "test", "fail", r#"{"msg":"The disk is full."}"#, ""),
    ]));
    // A run from the editor first (someone is watching): no alert.
    let args = format!(r#"{{"id":"{}","example":null,"until":null,"watching":true}}"#, a);
    let t = ok(&admin.exec_cmd("automations", "automations", "run", &args)).get_object("data").get_string("id");
    assert_eq!(wait(&mut admin, &t).get_string("status"), "failed");
    let run = run_it(&mut admin, &a, "{}");
    assert_eq!(run.get_string("status"), "failed");
    let file = inst.dir.join("runtime").join("app").join("alerts").join("recent.json");
    let end = Instant::now() + Duration::from_secs(10);
    let rows = loop {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let rows: Vec<DataObject> = if text.is_empty() { Vec::new() } else {
            let a = DataObject::from_string(&text).get_array("rows");
            (0..a.len()).map(|i| a.get_object(i)).filter(|r| r.get_string("kind") == "automations.failed").collect()
        };
        if !rows.is_empty() || Instant::now() > end { break rows; }
        std::thread::sleep(Duration::from_millis(100));
    };
    assert_eq!(rows.len(), 1, "one alert, for the real run only: {:?}", rows.iter().map(|r| r.to_string()).collect::<Vec<_>>());
    let r = &rows[0];
    assert_eq!(r.get_string("title"), "Nightly backup failed");
    assert!(r.get_string("body").contains("The disk is full."), "{}", r.to_string());
    assert_eq!(r.get_string("url"), format!("../automations/index.html#runs/{}", run.get_string("id")));
    assert_eq!(r.get_string("level"), "error");
    assert!(!r.get_boolean("record_only"));
    // Alert settings (under the bell) lists the kind, on by default.
    let kinds = ok(&admin.exec_cmd("app", "alerts", "kinds", "{}")).get_array("data");
    let k: Vec<DataObject> = (0..kinds.len()).map(|i| kinds.get_object(i)).filter(|k| k.get_string("kind") == "automations.failed").collect();
    assert_eq!(k.len(), 1);
    assert!(k[0].get_boolean("on"));
}
