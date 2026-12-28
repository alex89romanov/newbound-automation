//! The beginner flow's engine (7-BEGINNER B1): Run up to here (a run up to
//! a step), its label in run summaries, and the sentence (`describe`).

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

fn get_run(c: &mut Client, rid: &str) -> DataObject {
    ok(&c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid))).get_object("data")
}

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

/// Run up to here, as the editor calls it: automations.run with until, watched.
fn try_until(c: &mut Client, aid: &str, until: &str) -> Response {
    let args = format!(r#"{{"id":"{}","example":null,"until":"{}","watching":true,"nn_sessionid":""}}"#, aid, until);
    c.exec_cmd("automations", "automations", "run", &args)
}

/// Run from the list: automations.run, not watched.
fn run_from_list(c: &mut Client, aid: &str) -> Response {
    let args = format!(r#"{{"id":"{}","example":null,"until":null,"watching":false,"nn_sessionid":""}}"#, aid);
    c.exec_cmd("automations", "automations", "run", &args)
}

fn runs_of(c: &mut Client, aid: &str) -> ndata::dataarray::DataArray {
    let args = format!(r#"{{"automation":"{}","status":null,"limit":50,"before":null}}"#, aid);
    ok(&c.exec_cmd("automations", "runs", "list", &args)).get_array("data")
}

fn echo(id: &str, name: &str, v: i64) -> String {
    format!(r#"{{"id":"{}","name":"{}","kind":"command","params":{{"lib":"automations","ctl":"test","cmd":"echo","params":{{"value":{}}}}}}}"#, id, name, v)
}

fn start() -> Instance {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

#[test]
fn b01_run_up_to_here_runs_up_to_its_step_and_says_so() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Three","trigger":{{"kind":"manual"}},"steps":[{},{},{}]}}"#,
                                    echo("s1", "One", 1), echo("s2", "Two", 2), echo("s3", "Three", 3)));
    let rid = ok(&try_until(&mut c, &aid, "s2")).get_object("data").get_string("id");
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    let steps = run.get_array("steps");
    assert_eq!(steps.get_object(0).get_string("status"), "ok");
    assert_eq!(steps.get_object(1).get_string("status"), "ok");
    assert_eq!(steps.get_object(2).get_string("status"), "skipped");
    assert!(steps.get_object(2).get_string("error").contains("this run stopped after step Two"), "{}", run.to_string());
    assert_eq!(run.get_string("note"), "Stopped after step Two (Run up to here).");
    assert_eq!(run.get_object("trigger").get_string("until"), "s2");

    // The run list says how each started: "run up to 2", then "run".
    let r = run_from_list(&mut c, &aid);
    let real = ok(&r).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &real).get_string("status"), "ok");
    let rows = runs_of(&mut c, &aid);
    let label = |id: &str| rows.objects().iter().map(|x| x.object()).find(|x| x.get_string("id") == id).unwrap().get_string("label");
    assert_eq!(label(&rid), "run up to 2");
    assert_eq!(label(&real), "run");
    assert!(rows.objects().iter().all(|x| !x.object().has("test")));
}

#[test]
fn b02_run_up_to_an_unknown_step_is_refused() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"One","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "One", 1)));
    let j = try_until(&mut c, &aid, "s9").json();
    assert_eq!(j.get_string("status"), "err");
    assert!(j.get_string("msg").contains("no step s9"), "{}", j.to_string());
    assert_eq!(runs_of(&mut c, &aid).len(), 0);
}

#[test]
fn b03_a_failed_run_up_to_here_does_not_start_on_failure() {
    let inst = start();
    let mut c = inst.login_admin();
    let tell = save(&mut c, &format!(r#"{{"name":"Tell","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "Say", 1)));
    let fail = r#"{"id":"s1","name":"Break","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"fail","params":{"msg":"boom"}}}"#;
    let aid = save(&mut c, &format!(r#"{{"name":"Breaks","trigger":{{"kind":"manual"}},"on_failure":"{}","steps":[{},{}]}}"#,
                                    tell, fail, echo("s2", "After", 2)));
    let rid = ok(&try_until(&mut c, &aid, "s1")).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &rid).get_string("status"), "failed");
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(runs_of(&mut c, &tell).len(), 0, "Run up to here started on_failure");

    // A run from the list does start it.
    let r = run_from_list(&mut c, &aid);
    let real = ok(&r).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &real).get_string("status"), "failed");
    let end = Instant::now() + Duration::from_secs(30);
    while runs_of(&mut c, &tell).len() == 0 {
        assert!(Instant::now() < end, "on_failure never started");
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn b04_describe_and_the_list_say_the_same_sentence() {
    let inst = start();
    let mut c = inst.login_admin();
    let rec = format!(r#"{{"name":"Nightly","trigger":{{"kind":"schedule","every":{{"n":1,"unit":"days"}},"at":"02:00"}},"steps":[{},{}]}}"#,
                      echo("s1", "Zip Documents", 1), echo("s2", "", 2));
    let d = ok(&c.exec_cmd("automations", "automations", "describe", &format!(r#"{{"automation":{}}}"#, rec))).get_object("data");
    assert_eq!(d.get_string("sentence"), "Every day at 2:00, zip Documents, then run echo.");
    assert_eq!(d.get_array("parts").get_object(0).get_string("kind"), "trigger");
    let aid = save(&mut c, &rec);
    let list = ok(&c.exec_cmd("automations", "automations", "list", "{}")).get_array("data");
    let row = list.objects().iter().map(|x| x.object()).find(|x| x.get_string("id") == aid).unwrap();
    assert_eq!(row.get_string("sentence"), d.get_string("sentence"));
    // Not JSON: a sentence, not a crash.
    let bad = c.exec_cmd("automations", "automations", "describe", r#"{"automation":"not json"}"#).json();
    assert_eq!(bad.get_string("status"), "err");
}
