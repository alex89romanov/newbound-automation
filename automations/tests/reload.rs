//! Hot reload (test campaign phase 2, AUTO-T39 and AUTO-T94): Peers →
//! Update All or a publish swaps the library's dylib under a running
//! Newbound, and flowlang's hotswap poller loads the new generation. The
//! engine keeps its state in the platform's globals, so armed event
//! automations and runs in progress must carry on (runs do; the first
//! event after a reload is missed, see known_bug_t39).
//!
//! The test swaps the instance's copy of the dylib for a fresh copy of the
//! same build (new mtime), which is what the poller looks at. Its own
//! binary, because it sets NEWBOUND_FFI_POLL_MS for every instance it starts.
#![allow(dead_code)]

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::json;
use std::time::{Duration, Instant, SystemTime};

fn start_fast_poll() -> Instance {
    std::env::set_var("NEWBOUND_FFI_POLL_MS", "250");
    start()
}

/// How many generations of the library this instance has loaded.
fn generations(inst: &Instance) -> usize {
    inst.log().matches("hotswap: loaded 'automations' generation").count()
}

/// Replaces the instance's dylib with a fresh copy (same code, new file
/// time) and waits until the poller has loaded it.
fn reload(inst: &Instance) {
    let before = generations(inst);
    let lib = inst.dir.join("automations").join("target").join("release").join(dylib_name());
    let tmp = lib.with_extension("swap");
    std::fs::copy(&lib, &tmp).expect("copy the dylib");
    // A copy may keep the old file time (macOS); the poller compares it.
    let f = std::fs::OpenOptions::new().write(true).open(&tmp).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(5)).unwrap();
    drop(f);
    std::fs::rename(&tmp, &lib).expect("swap the dylib");
    let end = Instant::now() + Duration::from_secs(30);
    while generations(inst) <= before {
        assert!(Instant::now() < end, "no reload within 30 s:\n{}", inst.log());
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// AUTO-T39, expected-fail. After a hot reload (Peers → Update All, a
/// publish) the first app event for each watched pair is missed: the new
/// generation registers its commands over the registry entries the engine
/// had pointed at its event handler (engine/arm.rs point_slot), so the
/// event reaches a slot's fallback body, which re-arms the slots and drops
/// the event (engine/event_slot_N.rs). Events that arrive together right
/// after the reload are all lost; later ones start runs again. A fix needs
/// a way to re-arm when a generation loads (flowlang hotswap has no hook).
/// When fixed: assert the first matching event after the reload starts a run.
#[test]
fn known_bug_t39_the_first_app_event_after_a_hot_reload_is_missed() {
    let inst = start_fast_poll();
    let mut c = inst.login_admin();
    let a = save(&mut c, &json!({"name": "On ping", "trigger": {"kind": "event", "app": "automations_test", "event": "ping", "match": {"who": "me"}},
        "steps": [{"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "{{trigger.data.n}}"}}}]}));
    let ping = |c: &mut Client, d: &str| { ok(&c.exec_cmd("automations", "test", "ping", &format!(r#"{{"data":{}}}"#, d))); };
    ping(&mut c, r#"{"who":"me","n":1}"#);
    wait_runs(&mut c, &a, 1);

    reload(&inst);

    // TODAY: the first matching event after the reload starts nothing.
    ping(&mut c, r#"{"who":"me","n":2}"#);
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(runs_of(&mut c, &a).len(), 1, "the first event after the reload started a run (fixed? see the doc comment)");
    assert!(inst.log().contains("reached an un-armed listener slot and was missed"), "{}", inst.log());

    // The slots are armed again: the next matching event starts a run, and
    // a non-matching one doesn't.
    ping(&mut c, r#"{"who":"you","n":3}"#);
    ping(&mut c, r#"{"who":"me","n":4}"#);
    let end = Instant::now() + Duration::from_secs(20);
    while runs_of(&mut c, &a).len() < 2 {
        assert!(Instant::now() < end, "no run after the slots were armed again. Log:\n{}", inst.log());
        std::thread::sleep(Duration::from_millis(100));
    }
    let rs = runs_of(&mut c, &a);
    let newest = wait(&mut c, &rs[0].get_string("id"));
    assert_eq!(newest.get_string("status"), "ok", "{}", newest.to_string());
    assert_eq!(newest.get_object("trigger").get_object("data").get_int("n"), 4);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(runs_of(&mut c, &a).len(), 2, "the non-matching event started a run, or one fired twice");
}

/// AUTO-T94: a run whose step is going when the library reloads finishes
/// cleanly (the old generation's code is still on its stack), its next
/// step runs on the new one, and Newbound keeps answering.
#[test]
fn t94_a_run_in_progress_finishes_across_a_hot_reload() {
    let inst = start_fast_poll();
    let mut c = inst.login_admin();
    let a = save(&mut c, &json!({"name": "Across a reload", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "sleep", "params": {"ms": 4000}}},
        {"id": "s2", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "after"}}}]}));
    let rid = run_now(&mut c, &a, "");
    wait_until("step 1 to start", 30, || {
        let r = get_run(&mut c, &rid);
        step(&r, 0).get_string("status") == "running"
    });
    reload(&inst);
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(step(&run, 1).get_object("output").get_object("data").get_string("value"), "after");
    assert!(inst.log().matches("panicked").count() == 0, "a panic in the log:\n{}", inst.log());

    // And a new run after the reload works.
    let r2 = run_now(&mut c, &a, "");
    let run2 = wait(&mut c, &r2);
    assert_eq!(run2.get_string("status"), "ok", "{}", run2.to_string());
}

/// AUTO-T93: an update (Peers → Update All installs the new library and
/// the dylib reloads) over a device with automations of every trigger
/// kind, a credential and run history: the list loads with its last and
/// next runs, the schedule stays armed, the webhook answers to its old
/// token, a step still gets the credential, and the history is still there.
/// Automation records haven't changed shape since library v5; older run
/// records are covered by aut1.rs u05.
#[test]
fn t93_an_update_keeps_automations_credentials_schedules_and_history() {
    let inst = start_fast_poll();
    let mut c = inst.login_admin();
    vault_set(&mut c, "site_token", "Qa-t93-not-a-real-token");
    let sched = save(&mut c, &json!({"name": "Every two hours", "trigger": {"kind": "schedule", "every": {"n": 2, "unit": "hours"}},
        "steps": [{"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let hook = save_full(&mut c, &json!({"name": "Hook", "trigger": {"kind": "webhook"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "{{trigger.body.x}}"}}}]}));
    let (hid, token) = (hook.get_object("data").get_string("id"), hook.get_string("token"));
    let secret_user = save(&mut c, &json!({"name": "Uses the token", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "len={{secret:site_token}}"}}}]}));
    let r1 = run_now(&mut c, &secret_user, "");
    let before = wait(&mut c, &r1);
    assert_eq!(before.get_string("status"), "ok", "{}", before.to_string());
    let next_before = list_row(&mut c, &sched).get_property("next_run");
    assert!(next_before.is_int(), "the schedule is armed: {}", list_row(&mut c, &sched).to_string());

    reload(&inst);

    // The list: every automation, the schedule's next run unchanged, the last run kept.
    let row = list_row(&mut c, &sched);
    assert_eq!(row.get_property("next_run").int(), next_before.int(), "{}", row.to_string());
    let row = list_row(&mut c, &secret_user);
    assert!(row.to_string().contains(&r1), "the last run is still listed: {}", row.to_string());
    assert_eq!(runs_of(&mut c, &secret_user).len(), 1);
    // The webhook answers to the token it had.
    let r = inst.client().request("POST", &format!("/automations/webhook?id={}", hid),
        &[("Content-Type", "application/json"), ("X-Automations-Token", &token)], Some(br#"{"x":"after"}"#));
    assert_eq!(r.status, 202, "{}", r.text());
    let run = wait(&mut c, &r.json().get_string("run"));
    assert_eq!(step(&run, 0).get_object("output").get_object("data").get_string("value"), "after", "{}", run.to_string());
    // The credential still resolves.
    let r2 = run_now(&mut c, &secret_user, "");
    let after = wait(&mut c, &r2);
    assert_eq!(after.get_string("status"), "ok", "{}", after.to_string());
    assert_eq!(step(&after, 0).get_object("output").to_string(), step(&before, 0).get_object("output").to_string());
}
