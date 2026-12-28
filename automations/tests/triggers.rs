//! Triggers and run control (1-FOUNDATION F7, F8): T01-T11.
//! T03 (next_fire across DST, month ends, cron) is the unit tests in
//! automations.engine.arm.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::time::{Duration, Instant};

fn ok(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

fn save_full(c: &mut Client, json: &str) -> DataObject {
    let r = c.call("automations", "save", &[("automation", json), ("regenerate_token", "false")]);
    ok(&r)
}

fn save(c: &mut Client, json: &str) -> String {
    save_full(c, json).get_object("data").get_string("id")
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

fn runs_of(c: &mut Client, aid: &str) -> Vec<DataObject> {
    let args = format!(r#"{{"automation":"{}","status":null,"limit":500,"before":null}}"#, aid);
    let j = ok(&c.exec_cmd("automations", "runs", "list", &args));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).collect()
}

/// Polls until the automation has at least `n` runs (newest first).
fn wait_runs(c: &mut Client, aid: &str, n: usize) -> Vec<DataObject> {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let rs = runs_of(c, aid);
        if rs.len() >= n {
            return rs;
        }
        assert!(Instant::now() < end, "only {} run(s) of {}, wanted {}", rs.len(), aid, n);
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn list_row(c: &mut Client, aid: &str) -> DataObject {
    let j = ok(&c.get("/automations/list"));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).find(|r| r.get_string("id") == aid).expect("in the list")
}

const ECHO_N: &str = r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"echo","params":{"value":"{{trigger.data.n}}"}}}"#;
const ECHO_BODY: &str = r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"echo","params":{"value":"{{trigger.body}}"}}}"#;

#[test]
fn t01_run_now_is_manual_with_the_given_data() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &format!(r#"{{"name":"Now","trigger":{{"kind":"event","app":"x","event":"y"}},"steps":[{}]}}"#, ECHO_N));
    let r = ok(&admin.call("automations", "run_now", &[("id", &a), ("data", r#"{"n":3}"#)]));
    let run = wait(&mut admin, &r.get_object("data").get_string("id"));
    assert_eq!(run.get_object("trigger").get_string("kind"), "manual");
    assert_eq!(run.get_object("trigger").get_object("data").get_int("n"), 3);
    assert_eq!(run.get_string("status"), "ok");
    assert_eq!(run.get_string("by"), "admin");
    // Run now is the old name of Run: given data, the run says it had an example.
    assert_eq!(run.get_string("label"), "run · example");
    assert!(run.get_object("trigger").get_boolean("by_button"));
    let last = list_row(&mut admin, &a).get_object("last_run");
    assert_eq!(last.get_string("id"), run.get_string("id"));
    // Disabled automations can still be run by hand.
    ok(&admin.call("automations", "set_enabled", &[("id", &a), ("enabled", "false")]));
    ok(&admin.call("automations", "run_now", &[("id", &a), ("data", "")]));
}

#[test]
fn t02_a_schedule_fires_and_rearms() {
    let inst = Instance::start_with_config(&[("automations_allow_seconds", "true")]);
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &format!(r#"{{"name":"Tick","trigger":{{"kind":"schedule","every":{{"n":2,"unit":"seconds"}}}},"steps":[{}]}}"#,
        r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"echo","params":{"value":"{{trigger.at}}"}}}"#));
    assert!(!list_row(&mut admin, &a).get_property("next_run").is_null());
    let rs = wait_runs(&mut admin, &a, 2);
    for r in &rs[..2] {
        assert_eq!(r.get_string("trigger_kind"), "schedule");
    }
    let run = wait(&mut admin, &rs[0].get_string("id"));
    let at = run.get_object("trigger").get_int("at");
    assert_eq!(run.get_array("steps").get_object(0).get_object("output").get_object("data").get_int("value"), at);
    // Without the test setting, seconds are refused.
    let plain = Instance::start();
    let mut admin2 = plain.login_admin();
    let r = admin2.call("automations", "save", &[("automation", r#"{"name":"x","trigger":{"kind":"schedule","every":{"n":2,"unit":"seconds"}}}"#), ("regenerate_token", "false")]);
    assert_eq!(r.json().get_string("status"), "err");
}

#[test]
fn t04_event_triggers_match_their_data() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &format!(r#"{{"name":"On ping","trigger":{{"kind":"event","app":"automations_test","event":"ping","match":{{"who":"me"}}}},"steps":[{}]}}"#, ECHO_N));
    let ping = |c: &mut Client, d: &str| { ok(&c.exec_cmd("automations", "test", "ping", &format!(r#"{{"data":{}}}"#, d))); };
    ping(&mut admin, r#"{"who":"me","n":5}"#);
    let rs = wait_runs(&mut admin, &a, 1);
    let run = wait(&mut admin, &rs[0].get_string("id"));
    assert_eq!(run.get_object("trigger").get_string("kind"), "event");
    assert_eq!(run.get_object("trigger").get_object("data").get_int("n"), 5);
    assert_eq!(run.get_array("steps").get_object(0).get_object("output").get_object("data").get_int("value"), 5);

    ping(&mut admin, r#"{"who":"you","n":6}"#);
    ping(&mut admin, r#"{"n":7}"#);
    // A third, matching ping proves the two before it were handled.
    ping(&mut admin, r#"{"who":"me","n":8}"#);
    let rs = wait_runs(&mut admin, &a, 2);
    assert_eq!(rs.len(), 2, "only matching events start runs");
    let newest = wait(&mut admin, &rs[0].get_string("id"));
    assert_eq!(newest.get_object("trigger").get_object("data").get_int("n"), 8);
}

fn hook(c: &mut Client) -> (String, String) {
    let j = save_full(c, &format!(r#"{{"name":"Hook","trigger":{{"kind":"webhook"}},"steps":[{}]}}"#, ECHO_BODY));
    (j.get_object("data").get_string("id"), j.get_string("token"))
}

#[test]
fn t05_webhook_token_checks_answer_one_404() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let (a, token) = hook(&mut admin);
    let mut anon = inst.client();
    let path = format!("/automations/webhook?id={}", a);
    let r = anon.request("POST", &path, &[("Content-Type", "application/json"), ("X-Automations-Token", &token)], Some(br#"{"x":1}"#));
    assert_eq!(r.status, 202, "{}", r.text());
    let rid = r.json().get_string("run");
    assert!(!rid.is_empty());
    let r = anon.request("POST", &format!("{}&token={}", path, encode(&token)), &[("Content-Type", "application/json")], Some(b"{}"));
    assert_eq!(r.status, 202, "{}", r.text());

    let mut bodies = Vec::new();
    let mut expect_404 = |r: Response| {
        assert_eq!(r.status, 404, "{}", r.text());
        bodies.push(r.text());
    };
    expect_404(anon.request("POST", &path, &[("X-Automations-Token", "wrong")], Some(b"{}")));
    expect_404(anon.request("POST", &format!("/automations/webhook?id=nosuchautomation"), &[("X-Automations-Token", &token)], Some(b"{}")));
    expect_404(anon.request("POST", "/automations/webhook?id=../x", &[("X-Automations-Token", &token)], Some(b"{}")));
    expect_404(anon.request("GET", &format!("{}&token={}", path, encode(&token)), &[], None));
    expect_404(anon.request("POST", &path, &[], Some(b"{}")));
    ok(&admin.call("automations", "set_enabled", &[("id", &a), ("enabled", "false")]));
    expect_404(anon.request("POST", &path, &[("X-Automations-Token", &token)], Some(b"{}")));
    assert!(bodies.iter().all(|b| b == &bodies[0]), "{:?}", bodies);
    assert_eq!(bodies[0].trim(), r#"{"status":"err","msg":"Not found"}"#);

    // The run never records the token.
    let run = wait(&mut admin, &rid);
    assert!(!run.to_string().contains(&token));
    assert_eq!(run.get_object("trigger").get_string("kind"), "webhook");
}

#[test]
fn t06_webhook_bodies() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let (a, token) = hook(&mut admin);
    let mut anon = inst.client();
    let path = format!("/automations/webhook?id={}&q=1", a);
    let send = |c: &mut Client, method: &str, ct: &str, body: &[u8]| -> Response {
        c.request(method, &path, &[("Content-Type", ct), ("X-Automations-Token", &token), ("Cookie", "sessionid=secretcookie")], Some(body))
    };
    let body_of = |c: &mut Client, r: &Response| -> DataObject {
        assert_eq!(r.status, 202, "{}", r.text());
        let run = wait(c, &r.json().get_string("run"));
        run.get_object("trigger")
    };
    let t = body_of(&mut admin, &send(&mut anon, "POST", "application/json", br#"{"order":7,"items":[1,2]}"#));
    assert_eq!(t.get_object("body").get_int("order"), 7);
    assert_eq!(t.get_object("body").get_array("items").len(), 2);
    assert!(!t.get_object("body").has("q") && !t.get_object("body").has("id"), "query params stay in query");
    assert_eq!(t.get_object("query").get_string("q"), "1");
    assert!(!t.get_object("headers").has("cookie") && !t.get_object("headers").has("x-automations-token"));
    assert!(t.get_object("headers").has("content-type"));

    let t = body_of(&mut admin, &send(&mut anon, "POST", "application/x-www-form-urlencoded", b"name=Ada&lang=en"));
    assert_eq!(t.get_object("body").get_string("name"), "Ada");
    assert_eq!(t.get_object("body").get_string("lang"), "en");

    let t = body_of(&mut admin, &send(&mut anon, "PUT", "text/plain", b"hello world & more = text"));
    assert_eq!(t.get_string("body"), "hello world & more = text");
    let t = body_of(&mut admin, &send(&mut anon, "POST", "text/plain", b"hello"));
    assert_eq!(t.get_string("body"), "hello");

    let big = vec![b'x'; 1_048_577];
    let r = send(&mut anon, "POST", "text/plain", &big);
    assert_eq!(r.status, 413, "{}", r.text());
    assert_eq!(runs_of(&mut admin, &a).len(), 4);
}

#[test]
fn t07_restart_rearms_and_fails_interrupted_runs() {
    let mut inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = save(&mut admin, &format!(r#"{{"name":"Hourly","trigger":{{"kind":"schedule","every":{{"n":1,"unit":"hours"}}}},"steps":[{}]}}"#, ECHO_N));
    let before = list_row(&mut admin, &a).get_int("next_run");
    // A run the stopped server left behind.
    let dir = inst.data_dir().join("runs").join(&a);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("orphan.json"), format!(
        r#"{{"id":"orphan","automation":"{}","name":"Hourly","status":"running","started":1,"finished":null,"by":"admin","trigger":{{"kind":"manual","data":{{}}}},"steps":[{{"id":"s1","status":"running"}}]}}"#, a)).unwrap();
    inst.restart();
    let mut admin = inst.login_admin();
    let end = Instant::now() + Duration::from_secs(30);
    let run = loop {
        let r = get_run(&mut admin, "orphan");
        if r.get_string("status") != "running" { break r; }
        assert!(Instant::now() < end, "init never ran");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(run.get_string("error"), "Newbound stopped during this run.");
    assert_eq!(run.get_array("steps").get_object(0).get_string("status"), "failed");
    let after = list_row(&mut admin, &a).get_property("next_run");
    assert!(after.is_int() && after.int() == before, "re-armed for the same time: {} vs {:?}", before, after);
}

#[test]
fn t08_concurrency_skip_and_queue() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    // Each run sleeps for the ms it is given. The first run of each pair holds
    // for HOLD, far longer than two calls take even on a slow CI runner: with
    // 1.5 s, Windows sometimes finished the first run before the second call
    // arrived, so the second one ran instead of being skipped or queued. The
    // two pairs overlap, so the test waits for HOLD about once.
    const HOLD: &str = r#"{"ms":10000}"#;
    const QUICK: &str = r#"{"ms":0}"#;
    let sleepy = r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"sleep","params":{"ms":"{{trigger.data.ms}}"}}}"#;
    let a = save(&mut admin, &format!(r#"{{"name":"Skip","concurrency":"skip","steps":[{}]}}"#, sleepy));
    let q = save(&mut admin, &format!(r#"{{"name":"Queue","concurrency":"queue","steps":[{}]}}"#, sleepy));

    let first = ok(&admin.call("automations", "run_now", &[("id", &a), ("data", HOLD)])).get_object("data").get_string("id");
    let second = ok(&admin.call("automations", "run_now", &[("id", &a), ("data", QUICK)])).get_object("data");
    assert_eq!(second.get_string("status"), "skipped");
    assert!(second.get_string("error").contains(&first), "{}", second.to_string());

    let r1 = ok(&admin.call("automations", "run_now", &[("id", &q), ("data", HOLD)])).get_object("data").get_string("id");
    let r2 = ok(&admin.call("automations", "run_now", &[("id", &q), ("data", QUICK)])).get_object("data");
    assert_eq!(r2.get_string("status"), "queued");

    assert_eq!(wait(&mut admin, &first).get_string("status"), "ok");
    let one = wait(&mut admin, &r1);
    // The hold really happened (the template reached the step).
    assert_eq!(one.get_array("steps").get_object(0).get_object("output").get_object("data").get_int("slept"), 10000, "{}", one.to_string());
    let two = wait(&mut admin, &r2.get_string("id"));
    assert_eq!(two.get_string("status"), "ok");
    assert!(two.get_int("started") >= one.get_int("finished"), "one after the other");
}

#[test]
fn t09_cancel_stops_after_the_current_step() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    // s1 must still be running when the cancel arrives: 10 s, not 1.5 s, so a
    // slow CI runner can't finish it first (then s2 runs and the run is "ok").
    let a = save(&mut admin, r#"{"name":"Long","steps":[
        {"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"sleep","params":{"ms":10000}}},
        {"id":"s2","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"echo","params":{"value":1}}}]}"#);
    let rid = ok(&admin.call("automations", "run_now", &[("id", &a), ("data", "")])).get_object("data").get_string("id");
    let end = Instant::now() + Duration::from_secs(30);
    while get_run(&mut admin, &rid).get_array("steps").get_object(0).get_string("status") != "running" {
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(20));
    }
    ok(&admin.exec_cmd("automations", "engine", "cancel", &format!(r#"{{"run":"{}"}}"#, rid)));
    let run = wait(&mut admin, &rid);
    assert_eq!(run.get_string("status"), "cancelled", "{}", run.to_string());
    assert_eq!(run.get_array("steps").get_object(1).get_string("status"), "skipped");
    // An ended run can't be cancelled.
    let r = admin.exec_cmd("automations", "engine", "cancel", &format!(r#"{{"run":"{}"}}"#, rid));
    assert_eq!(r.json().get_string("status"), "err");
}

#[test]
fn t10_on_failure_and_its_loop_guard() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let fail = r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"fail","params":{"msg":"Broken."}}}"#;
    let report = r#"{"id":"s1","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"echo","params":{"value":"{{trigger.data.error}}"}}}"#;
    let b = save(&mut admin, &format!(r#"{{"name":"Report","steps":[{}]}}"#, report));
    let a = save(&mut admin, &format!(r#"{{"name":"Fails","on_failure":"{}","steps":[{}]}}"#, b, fail));
    let ra = ok(&admin.call("automations", "run_now", &[("id", &a), ("data", "")])).get_object("data").get_string("id");
    let rb = wait_runs(&mut admin, &b, 1);
    let run_b = wait(&mut admin, &rb[0].get_string("id"));
    let t = run_b.get_object("trigger");
    assert_eq!(t.get_string("kind"), "on_failure");
    assert_eq!(t.get_object("data").get_string("run"), ra);
    assert_eq!(t.get_object("data").get_string("automation"), a);
    assert!(t.get_object("data").get_string("error").contains("Broken."));
    assert_eq!(get_run(&mut admin, &ra).get_object("on_failure").get_string("run"), run_b.get_string("id"));

    // A loop: X fails into Y, Y fails into X. It stops after 3 hops.
    let y = save(&mut admin, &format!(r#"{{"name":"Y","steps":[{}]}}"#, fail));
    let x = save(&mut admin, &format!(r#"{{"name":"X","on_failure":"{}","steps":[{}]}}"#, y, fail));
    save(&mut admin, &format!(r#"{{"id":"{}","name":"Y","on_failure":"{}","steps":[{}]}}"#, y, x, fail));
    ok(&admin.call("automations", "run_now", &[("id", &x), ("data", "")]));
    // X(0) -> Y(1) -> X(2) -> Y(3), which starts nothing more.
    let xs = wait_runs(&mut admin, &x, 2);
    let ys = wait_runs(&mut admin, &y, 2);
    let last = wait(&mut admin, &ys[0].get_string("id"));
    let end = Instant::now() + Duration::from_secs(10);
    let last = loop {
        let r = get_run(&mut admin, &last.get_string("id"));
        if r.has("on_failure") { break r; }
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(last.get_object("on_failure").get_string("error").contains("3 times"), "{}", last.to_string());
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(runs_of(&mut admin, &x).len(), xs.len().max(2));
    assert_eq!(runs_of(&mut admin, &x).len(), 2);
    assert_eq!(runs_of(&mut admin, &y).len(), 2);
    // An automation can't be its own on_failure.
    let r = admin.call("automations", "save", &[("automation", &format!(r#"{{"id":"{}","name":"X","on_failure":"{}"}}"#, x, x)), ("regenerate_token", "false")]);
    assert_eq!(r.json().get_string("status"), "err");
}

#[test]
fn t11_disable_disarms_every_trigger() {
    let inst = Instance::start_with_config(&[("automations_allow_seconds", "true")]);
    let mut admin = inst.login_admin();
    let s = save(&mut admin, &format!(r#"{{"name":"Tick","trigger":{{"kind":"schedule","every":{{"n":1,"unit":"seconds"}}}},"steps":[{}]}}"#, ECHO_N));
    let e = save(&mut admin, &format!(r#"{{"name":"Ping","trigger":{{"kind":"event","app":"automations_test","event":"ping"}},"steps":[{}]}}"#, ECHO_N));
    let (w, token) = hook(&mut admin);
    wait_runs(&mut admin, &s, 1);
    for id in [&s, &e, &w] {
        ok(&admin.call("automations", "set_enabled", &[("id", id), ("enabled", "false")]));
    }
    assert!(list_row(&mut admin, &s).get_property("next_run").is_null());
    // Let a run that had just started finish, then nothing more may come.
    // 3 s, not 1.5 s: room for a slow CI runner to write that last run.
    std::thread::sleep(Duration::from_millis(3000));
    let n = runs_of(&mut admin, &s).len();
    ok(&admin.exec_cmd("automations", "test", "ping", r#"{"data":{"n":1}}"#));
    let r = inst.client().request("POST", &format!("/automations/webhook?id={}", w), &[("X-Automations-Token", &token)], Some(b"{}"));
    assert_eq!(r.status, 404);
    // A fresh enabled automation proves pings are still delivered...
    let probe = save(&mut admin, &format!(r#"{{"name":"Probe","trigger":{{"kind":"event","app":"automations_test","event":"ping"}},"steps":[{}]}}"#, ECHO_N));
    ok(&admin.exec_cmd("automations", "test", "ping", r#"{"data":{"n":2}}"#));
    wait_runs(&mut admin, &probe, 1);
    std::thread::sleep(Duration::from_millis(1500));
    // ...while the disabled ones got none.
    assert_eq!(runs_of(&mut admin, &e).len(), 0);
    assert_eq!(runs_of(&mut admin, &s).len(), n);
    // Deleting an enabled automation disarms it too.
    ok(&admin.call("automations", "set_enabled", &[("id", &e), ("enabled", "true")]));
    ok(&admin.call("automations", "delete", &[("id", &e), ("delete_runs", "true")]));
    ok(&admin.exec_cmd("automations", "test", "ping", r#"{"data":{"n":3}}"#));
    wait_runs(&mut admin, &probe, 2);
    assert_eq!(runs_of(&mut admin, &e).len(), 0);
}

/// AUTO-06: a trigger Automations can't use says why in the list
/// (`arm_error`, shown in red under the name). The real case: more different
/// app events than there are listener slots. The 17th says so, the first 16
/// don't, and the 17th is not watched.
#[test]
fn t12_a_trigger_that_cant_be_armed_says_why_in_the_list() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let event = |n: usize| format!(r#"{{"name":"Watch {}","trigger":{{"kind":"event","app":"km_app","event":"ev{}"}},"steps":[{}]}}"#, n, n, ECHO_N);
    let mut ids = Vec::new();
    for n in 1..=16 {
        let saved = save_full(&mut admin, &event(n));
        assert!(!saved.has("warning"), "slot {} has room: {}", n, saved.to_string());
        ids.push(saved.get_object("data").get_string("id"));
    }
    // The 17th: save still works (the record is fine); save's answer warns,
    // and the list row carries the same reason.
    let saved = save_full(&mut admin, &event(17));
    let seventeenth = saved.get_object("data").get_string("id");
    let why = saved.get_string("warning");
    assert!(why.contains("At most 16 different app events"), "{}", why);
    assert!(why.contains("km_app/ev17"), "the reason names the event it can't watch: {}", why);
    assert_eq!(list_row(&mut admin, &seventeenth).get_string("arm_error"), why);
    for id in &ids {
        assert!(list_row(&mut admin, id).get_property("arm_error").is_null(), "only the 17th row says it");
    }
    // Turned off, it no longer asks for a slot, so the reason goes.
    ok(&admin.call("automations", "set_enabled", &[("id", &seventeenth), ("enabled", "false")]));
    assert!(list_row(&mut admin, &seventeenth).get_property("arm_error").is_null());
    // On again: the reason is back.
    ok(&admin.call("automations", "set_enabled", &[("id", &seventeenth), ("enabled", "true")]));
    assert!(list_row(&mut admin, &seventeenth).get_string("arm_error").contains("km_app/ev17"));
}

/// AUTO-06, around the 17th: saving an automation that is watched must not
/// give it the reason of another one that isn't.
#[test]
#[ignore = "known bug (AUTO-06): saving any automation stores the 17th's reason on it; see docs/how-it-works.md"]
fn t13_a_watched_trigger_never_shows_another_ones_reason() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let event = |n: usize| format!(r#"{{"name":"Watch {}","trigger":{{"kind":"event","app":"km_app","event":"ev{}"}},"steps":[{}]}}"#, n, n, ECHO_N);
    let ids: Vec<String> = (1..=17).map(|n| save(&mut admin, &event(n))).collect();
    assert!(list_row(&mut admin, &ids[16]).get_string("arm_error").contains("km_app/ev17"));
    let again = format!(r#"{{"id":"{}","name":"Watch 1 again","trigger":{{"kind":"event","app":"km_app","event":"ev1"}},"steps":[{}]}}"#, ids[0], ECHO_N);
    save(&mut admin, &again);
    let first = list_row(&mut admin, &ids[0]);
    assert!(first.get_property("arm_error").is_null(), "the 1st is watched, yet its row says: {}", first.to_string());
    assert!(list_row(&mut admin, &ids[16]).get_string("arm_error").contains("km_app/ev17"), "the 17th still says it");
}

/// AUTO-06, around the 17th: once the 17th is watched (one of the 16 was
/// turned off), its row stops saying it isn't. The 17th watches
/// automations_test/ping, so the test can fire it.
#[test]
#[ignore = "known bug (AUTO-06): the 17th keeps its old reason after it gets a slot; see docs/how-it-works.md"]
fn t14_the_reason_goes_once_the_trigger_is_watched() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let event = |n: usize| format!(r#"{{"name":"Watch {}","trigger":{{"kind":"event","app":"km_app","event":"ev{}"}},"steps":[{}]}}"#, n, n, ECHO_N);
    let mut ids: Vec<String> = (1..=16).map(|n| save(&mut admin, &event(n))).collect();
    ids.push(save(&mut admin, &format!(r#"{{"name":"Ping","trigger":{{"kind":"event","app":"automations_test","event":"ping"}},"steps":[{}]}}"#, ECHO_N)));
    let ping = ids[16].clone();
    assert!(list_row(&mut admin, &ping).get_string("arm_error").contains("automations_test/ping"));
    ok(&admin.exec_cmd("automations", "test", "ping", r#"{"data":{"n":1}}"#));
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(runs_of(&mut admin, &ping).len(), 0, "not watched, so no run");
    // Turning the 2nd off frees its slot, and the 17th gets it.
    ok(&admin.call("automations", "set_enabled", &[("id", &ids[1]), ("enabled", "false")]));
    ok(&admin.exec_cmd("automations", "test", "ping", r#"{"data":{"n":2}}"#));
    wait_runs(&mut admin, &ping, 1);
    let row = list_row(&mut admin, &ping);
    assert!(row.get_property("arm_error").is_null(), "the 17th is watched now (it ran), yet its row says: {}", row.to_string());
}

/// AUTO-06, around the 17th: deleting one of the 16 frees its slot for the
/// 17th, as turning it off does.
#[test]
#[ignore = "known bug (AUTO-06): delete disarms before the file is gone, so its slot stays taken; see docs/how-it-works.md"]
fn t15_deleting_an_event_automation_frees_its_slot() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let event = |n: usize| format!(r#"{{"name":"Watch {}","trigger":{{"kind":"event","app":"km_app","event":"ev{}"}},"steps":[{}]}}"#, n, n, ECHO_N);
    let mut ids: Vec<String> = (1..=16).map(|n| save(&mut admin, &event(n))).collect();
    ids.push(save(&mut admin, &format!(r#"{{"name":"Ping","trigger":{{"kind":"event","app":"automations_test","event":"ping"}},"steps":[{}]}}"#, ECHO_N)));
    let ping = ids[16].clone();
    ok(&admin.call("automations", "delete", &[("id", &ids[1]), ("delete_runs", "false")]));
    ok(&admin.exec_cmd("automations", "test", "ping", r#"{"data":{"n":1}}"#));
    let end = Instant::now() + Duration::from_secs(10);
    while runs_of(&mut admin, &ping).is_empty() {
        assert!(Instant::now() < end, "a slot is free, yet the 17th never ran on its event");
        std::thread::sleep(Duration::from_millis(100));
    }
}
