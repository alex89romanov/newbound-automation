//! AUT-1 R1–R2: one `automations.run` for every Run button, how a run says
//! it started (`run`, `run · example`, `run up to N`), `example` instead of
//! `test` in new records, who ran it (`by` stays the login id; `by_name`,
//! `by_me`, `by_kind` are read-time), and run records from before AUT-1.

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

/// automations.run as the page calls it. `example` and `until` are JSON
/// values (null, an object, a string).
fn run(c: &mut Client, aid: &str, example: &str, until: &str, watching: bool) -> Response {
    let args = format!(r#"{{"id":"{}","example":{},"until":{},"watching":{}}}"#, aid, example, until, watching);
    c.exec_cmd("automations", "automations", "run", &args)
}

fn run_ok(c: &mut Client, aid: &str, example: &str, until: &str, watching: bool) -> DataObject {
    let rid = ok(&run(c, aid, example, until, watching)).get_object("data").get_string("id");
    wait(c, &rid)
}

fn runs_of(c: &mut Client, aid: &str) -> Vec<DataObject> {
    let args = format!(r#"{{"automation":"{}","status":null,"limit":50,"before":null}}"#, aid);
    let a = ok(&c.exec_cmd("automations", "runs", "list", &args)).get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).collect()
}

fn row(c: &mut Client, aid: &str, rid: &str) -> DataObject {
    runs_of(c, aid).into_iter().find(|r| r.get_string("id") == rid).unwrap_or_else(|| panic!("no row for {}", rid))
}

fn echo(id: &str, value: &str) -> String {
    format!(r#"{{"id":"{}","kind":"command","params":{{"lib":"automations","ctl":"test","cmd":"echo","params":{{"value":{}}}}}}}"#, id, value)
}

const FAIL: &str = r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"fail","params":{"msg":"The disk is full."}}}"#;

fn start() -> Instance {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

fn alerts(inst: &Instance) -> Vec<DataObject> {
    let file = inst.dir.join("runtime").join("app").join("alerts").join("recent.json");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    if text.is_empty() {
        return Vec::new();
    }
    let a = DataObject::from_string(&text).get_array("rows");
    (0..a.len()).map(|i| a.get_object(i)).filter(|r| r.get_string("kind") == "automations.failed").collect()
}

#[test]
fn u01_run_with_an_example_starts_like_the_real_trigger() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Hook","trigger":{{"kind":"webhook"}},"steps":[{}]}}"#, echo("s1", r#""{{trigger.body.text}} {{trigger.query.a}}""#)));
    let r = run_ok(&mut c, &aid, r#"{"body":{"text":"hi"},"query":{"a":"1"}}"#, "null", true);
    assert_eq!(r.get_string("status"), "ok", "{}", r.to_string());
    let t = r.get_object("trigger");
    assert_eq!(t.get_string("kind"), "webhook");
    assert_eq!(t.get_string("method"), "POST");
    assert!(t.get_boolean("by_button") && t.get_boolean("example") && t.get_boolean("watching"));
    assert!(!t.has("test"), "the record says example, not test: {}", t.to_string());
    assert_eq!(r.get_array("steps").get_object(0).get_object("output").get_object("data").get_string("value"), "hi 1");
    assert_eq!(r.get_string("label"), "run · example");
    let row = row(&mut c, &aid, &r.get_string("id"));
    assert_eq!(row.get_string("label"), "run · example");
    assert_eq!(row.get_string("trigger_kind"), "webhook");
    assert!(row.get_boolean("by_button") && row.get_boolean("example"));
    assert!(!row.has("test"));

    // An event automation: the example is the event data.
    let ev = save(&mut c, &format!(r#"{{"name":"Motion","trigger":{{"kind":"event","app":"camera","event":"motion_begin"}},"steps":[{}]}}"#, echo("s1", r#""{{trigger.data.zone}}""#)));
    let r = run_ok(&mut c, &ev, r#"{"zone":"garage"}"#, "null", false);
    assert_eq!(r.get_object("trigger").get_string("app"), "camera");
    assert_eq!(r.get_array("steps").get_object(0).get_object("output").get_object("data").get_string("value"), "garage");
    assert!(!r.get_object("trigger").has("watching"));

    // No example: the automation's own kind, nothing marked as an example.
    let r = run_ok(&mut c, &aid, "null", "null", false);
    assert_eq!(r.get_object("trigger").get_string("kind"), "webhook");
    assert!(!r.get_object("trigger").has("example"));
    assert_eq!(r.get_string("label"), "run");
}

#[test]
fn u02_run_up_to_here_stops_after_the_step_and_says_so() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Three","trigger":{{"kind":"manual"}},"steps":[{},{},{}]}}"#, echo("s1", "1"), echo("s2", "2"), echo("s3", "3")));
    let r = run_ok(&mut c, &aid, "null", r#""s2""#, true);
    assert_eq!(r.get_string("status"), "ok");
    assert_eq!(r.get_array("steps").get_object(2).get_string("status"), "skipped");
    assert_eq!(r.get_array("steps").get_object(2).get_string("error"), "Not run: this run stopped after step s2.");
    assert_eq!(r.get_string("note"), "Stopped after step s2 (Run up to here).");
    assert_eq!(r.get_string("label"), "run up to 2");
    assert_eq!(row(&mut c, &aid, &r.get_string("id")).get_string("until"), "s2");
    // An unknown step and an example that isn't an object are refused, and nothing runs.
    let j = run(&mut c, &aid, "null", r#""s9""#, true).json();
    assert_eq!(j.get_string("status"), "err");
    assert!(j.get_string("msg").contains("no step s9"), "{}", j.to_string());
    let j = run(&mut c, &aid, r#""[1,2]""#, "null", true).json();
    assert_eq!(j.get_string("status"), "err");
    assert_eq!(j.get_string("msg"), "The example must be a JSON object.");
    assert_eq!(runs_of(&mut c, &aid).len(), 1);
}

#[test]
fn u03_a_watched_run_neither_alerts_nor_starts_on_failure_and_a_list_run_does_both() {
    let inst = start();
    let has_alerts = inst.dir.join("data").join("app").join("_ASSETS").join("alerts-sw.js").is_file();
    let mut c = inst.login_admin();
    let tell = save(&mut c, &format!(r#"{{"name":"Tell","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "1")));
    let aid = save(&mut c, &format!(r#"{{"name":"Nightly backup","trigger":{{"kind":"manual"}},"on_failure":"{}","steps":[{}]}}"#, tell, FAIL));
    // From the editor: someone is watching.
    let w = run_ok(&mut c, &aid, "null", "null", true);
    assert_eq!(w.get_string("status"), "failed");
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(runs_of(&mut c, &tell).len(), 0, "a watched run started on_failure");
    if has_alerts {
        assert_eq!(alerts(&inst).len(), 0, "a watched run raised an alert");
    }
    let w = get_run(&mut c, &w.get_string("id"));
    assert!(!w.has("on_failure"), "{}", w.to_string());
    // From the list: nobody is watching.
    let l = run_ok(&mut c, &aid, "null", "null", false);
    assert_eq!(l.get_string("status"), "failed");
    let end = Instant::now() + Duration::from_secs(30);
    while runs_of(&mut c, &tell).len() == 0 {
        assert!(Instant::now() < end, "on_failure never started after a list run");
        std::thread::sleep(Duration::from_millis(200));
    }
    if has_alerts {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let a = alerts(&inst);
            if a.len() == 1 {
                assert_eq!(a[0].get_string("url"), format!("../automations/index.html#runs/{}", l.get_string("id")));
                break;
            }
            assert!(Instant::now() < end, "alerts: {:?}", a.iter().map(|r| r.to_string()).collect::<Vec<_>>());
            std::thread::sleep(Duration::from_millis(100));
        }
    } else {
        eprintln!("u03: this Newbound has no Alerts; alerts not checked");
    }
}

#[test]
fn u04_who_ran_it_keeps_the_login_id_and_reads_the_name() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Mine","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "1")));
    let r = run_ok(&mut c, &aid, "null", "null", false);
    assert_eq!(r.get_string("by"), "admin");
    assert_eq!(r.get_string("by_name"), "Test Admin");
    assert!(r.get_boolean("by_me"));
    assert_eq!(r.get_string("by_kind"), "person");
    let row = row(&mut c, &aid, &r.get_string("id"));
    assert_eq!((row.get_string("by"), row.get_string("by_name"), row.get_boolean("by_me"), row.get_string("by_kind")),
               ("admin".to_string(), "Test Admin".to_string(), true, "person".to_string()));
    // The saved record holds only the login id: names are read when shown.
    let file = inst.data_dir().join("runs").join(&aid).join(format!("{}.json", r.get_string("id")));
    let saved = DataObject::from_string(&std::fs::read_to_string(&file).unwrap());
    assert_eq!(saved.get_string("by"), "admin");
    assert!(!saved.has("by_name") && !saved.has("by_me") && !saved.has("label"), "{}", saved.to_string());
}

/// Writes a run record the way an older version of the app did.
fn legacy(inst: &Instance, aid: &str, rid: &str, started: i64, status: &str, by: &str, trigger: &str) {
    let dir = inst.data_dir().join("runs").join(aid);
    std::fs::create_dir_all(&dir).unwrap();
    let rec = format!(r#"{{"id":"{}","automation":"{}","name":"Old","status":"{}","started":{},"finished":{},"by":"{}","owner":"admin","retry_of":null,"chain":0,"error":null,"trigger":{},"steps":[{{"id":"s1","kind":"command","status":"ok","attempt":1,"ms":3,"output":{{"value":1}},"error":null,"input":null,"name":"","peer":null,"started":{}}},{{"id":"s2","kind":"command","status":"skipped","attempt":0,"ms":0,"output":null,"error":"Not run: this try stopped after step s1.","input":null,"name":"","peer":null,"started":null}}]}}"#,
                      rid, aid, status, started, started + 5, by, trigger, started);
    std::fs::write(dir.join(format!("{}.json", rid)), rec).unwrap();
}

#[test]
fn u05_run_records_from_before_aut1_still_load() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Old","trigger":{{"kind":"webhook"}},"steps":[{},{}]}}"#, echo("s1", "1"), echo("s2", "2")));
    let t0 = 1_766_000_000_000i64;
    legacy(&inst, &aid, "oldtest", t0, "ok", "admin", r#"{"kind":"webhook","test":true,"method":"POST","body":{"a":1},"query":{},"headers":{},"data":{},"at":1}"#);
    legacy(&inst, &aid, "oldtry", t0 + 1, "ok", "admin", r#"{"kind":"manual","test":true,"until":"s1","data":{},"at":1}"#);
    legacy(&inst, &aid, "oldnow", t0 + 2, "cancelled", "admin", r#"{"kind":"manual","data":{},"at":1}"#);
    legacy(&inst, &aid, "oldhook", t0 + 3, "failed", "webhook", r#"{"kind":"webhook","method":"POST","body":null,"query":{},"headers":{},"data":{},"at":1}"#);
    legacy(&inst, &aid, "oldtimer", t0 + 4, "ok", "schedule", r#"{"kind":"schedule","data":{},"at":1}"#);
    legacy(&inst, &aid, "oldguess", t0 + 5, "ok", "", r#"{"kind":"manual","data":{},"at":1}"#);
    legacy(&inst, &aid, "oldpeer", t0 + 6, "ok", "5d1ea432-fc61-41e1-9b7e-000000000000", r#"{"kind":"manual","data":{},"at":1}"#);
    legacy(&inst, &aid, "olduser", t0 + 7, "ok", "tester", r#"{"kind":"manual","data":{},"at":1}"#);
    let rows = runs_of(&mut c, &aid);
    assert_eq!(rows.len(), 8);
    let by_id = |id: &str| rows.iter().find(|r| r.get_string("id") == id).unwrap().clone();
    // Labels: old test runs, tries and Run now read as runs; the rest keep their kind.
    assert_eq!(by_id("oldtest").get_string("label"), "run");
    assert_eq!(by_id("oldtry").get_string("label"), "run up to 1");
    assert_eq!(by_id("oldnow").get_string("label"), "run");
    assert_eq!(by_id("oldhook").get_string("label"), "webhook");
    assert_eq!(by_id("oldtimer").get_string("label"), "schedule");
    // Stored values are data: the status stays as it was saved.
    assert_eq!(by_id("oldnow").get_string("status"), "cancelled");
    assert_eq!(by_id("oldtest").get_string("trigger_kind"), "webhook");
    // Who: a person here, the viewer, a trigger word, nobody, an unknown device.
    assert_eq!((by_id("olduser").get_string("by_name"), by_id("olduser").get_boolean("by_me"), by_id("olduser").get_string("by_kind")),
               ("Test User".to_string(), false, "person".to_string()));
    assert!(by_id("oldtest").get_boolean("by_me"));
    for id in ["oldhook", "oldtimer", "oldguess", "oldpeer"] {
        let r = by_id(id);
        assert_eq!((r.get_string("by_name"), r.get_boolean("by_me"), r.get_string("by_kind")), (String::new(), false, String::new()), "{}", id);
    }
    assert_eq!(by_id("oldtimer").get_string("by"), "schedule");
    // runs.get answers the whole old record, unchanged, plus the read-time fields.
    let g = get_run(&mut c, "oldtry");
    assert!(g.get_object("trigger").get_boolean("test"));
    assert_eq!(g.get_array("steps").get_object(1).get_string("error"), "Not run: this try stopped after step s1.");
    assert_eq!(g.get_string("label"), "run up to 1");
    // Retrying an old test run makes a new record that says what it means.
    let r = ok(&c.exec_cmd("automations", "runs", "retry", r#"{"run":"oldtest"}"#)).get_object("data");
    let n = wait(&mut c, &r.get_string("id"));
    let t = n.get_object("trigger");
    assert!(!t.has("test") && t.get_boolean("by_button") && t.get_boolean("watching"), "{}", t.to_string());
    assert_eq!(n.get_string("retry_of"), "oldtest");
    assert_eq!(t.get_object("body").get_int("a"), 1);
    // The list and the automation still load.
    let list = ok(&c.exec_cmd("automations", "automations", "list", "{}")).get_array("data");
    assert_eq!(list.len(), 1);
}

#[test]
fn u06_the_old_names_still_work_for_one_version() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Hook","trigger":{{"kind":"webhook"}},"steps":[{},{}]}}"#, echo("s1", r#""{{trigger.body.text}}""#), echo("s2", "2")));
    // test_run: the example, until, watched; the record says example.
    let rid = ok(&c.exec_cmd("automations", "automations", "test_run", &format!(r#"{{"id":"{}","sample":{{"body":{{"text":"x"}}}},"until":"s1"}}"#, aid))).get_object("data").get_string("id");
    let r = wait(&mut c, &rid);
    let t = r.get_object("trigger");
    assert!(t.get_boolean("watching") && t.get_boolean("example") && t.get_boolean("by_button") && !t.has("test"), "{}", t.to_string());
    assert_eq!(t.get_string("kind"), "webhook");
    assert_eq!(r.get_string("label"), "run up to 1 · example");
    // run_now: kind manual, data as trigger.data, not watched.
    let rid = ok(&c.call("automations", "run_now", &[("id", &aid), ("data", r#"{"n":3}"#)])).get_object("data").get_string("id");
    let r = wait(&mut c, &rid);
    let t = r.get_object("trigger");
    assert_eq!(t.get_string("kind"), "manual");
    assert_eq!(t.get_object("data").get_int("n"), 3);
    assert!(t.get_boolean("by_button") && !t.has("watching") && !t.has("test"));
    assert_eq!(r.get_string("by"), "admin");
    let rid = ok(&c.call("automations", "run_now", &[("id", &aid), ("data", "")])).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &rid).get_string("label"), "run");
}

#[test]
fn u07_engine_run_refuses_trigger_data_that_isnt_an_object() {
    // engine.run is the entry timers, events and webhooks use. Like the
    // example in automations.run (u02), trigger_data must be a JSON object:
    // ndata's parser panics on other JSON, and the panic was the reply.
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"One","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "1")));
    for bad in [r#""[1,2]""#, r#""7""#, r#""\"hi\"""#, r#""{nope""#] {
        let args = format!(r#"{{"automation":"{}","trigger_kind":"manual","trigger_data":{},"by":null}}"#, aid, bad);
        let j = c.exec_cmd("automations", "engine", "run", &args).json();
        assert_eq!(j.get_string("status"), "err", "{}: {}", bad, j.to_string());
        assert_eq!(j.get_string("msg"), "trigger_data must be a JSON object.", "{}", bad);
    }
    assert_eq!(runs_of(&mut c, &aid).len(), 0, "nothing ran");
    // An object, as a string or a value, and nothing at all still start a run.
    for good in [r#""{\"n\":1}""#, r#"{"n":1}"#, "null", r#""""#] {
        let args = format!(r#"{{"automation":"{}","trigger_kind":"manual","trigger_data":{},"by":null}}"#, aid, good);
        let rid = ok(&c.exec_cmd("automations", "engine", "run", &args)).get_object("data").get_string("id");
        assert_eq!(wait(&mut c, &rid).get_string("status"), "ok", "{}", good);
    }
}
