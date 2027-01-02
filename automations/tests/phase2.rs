//! Test campaign phase 2 (2027-01-02): P1 scenarios from the test map
//! (reports/test-map-2027-01-01/automations.md, AUTO-T…) that had no test.
//!
//! A test named `known_bug_…` is a marked expected-fail: it asserts what
//! Automations does TODAY, which is wrong, and names the bug. It passes
//! while the bug is there. When someone fixes the bug it fails: then turn it
//! into the real check its doc comment describes.
#![allow(dead_code)]

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::json;
use std::time::{Duration, Instant};

fn esc(p: &std::path::Path) -> String {
    p.to_string_lossy().to_string()
}

fn delete(c: &mut Client, aid: &str, runs: bool) -> ndata::dataobject::DataObject {
    c.call("automations", "delete", &[("id", aid), ("delete_runs", if runs { "true" } else { "false" })]).json()
}

/// Waits until the run's first step has started.
fn wait_running(c: &mut Client, rid: &str) {
    wait_until("the run to start its step", 30, || {
        let r = get_run(c, rid);
        r.get_string("status") == "running" && step(&r, 0).get_string("status") == "running"
    });
}

// ------------------------------------------------------------ AUTO-T06

/// AUTO-T06, expected-fail. Deleting B while A names B under On failure
/// leaves A broken: A's next run fails validation before its first step,
/// though A's own steps are fine, and nothing warned at delete
/// (automations/delete.rs has no check; engine/check.rs:513-516 refuses the
/// run). The right behavior is open (warn at delete, or clear A's
/// on_failure, or let A run and say B is gone only when it fails).
/// When fixed: assert A's run is `ok` and its step ran.
#[test]
fn known_bug_t06_deleting_an_on_failure_target_breaks_the_automation_that_names_it() {
    let inst = start();
    let mut c = inst.login_admin();
    let b = save(&mut c, &json!({"name": "Tell me", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "b"}}}]}));
    let a = save(&mut c, &json!({"name": "Nightly backup", "trigger": {"kind": "manual"}, "on_failure": b, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "a"}}}]}));
    let run = { let r = run_now(&mut c, &a, ""); wait(&mut c, &r) };
    assert_eq!(run.get_string("status"), "ok", "before the delete: {}", run.to_string());

    let d = delete(&mut c, &b, true);
    assert_eq!(d.get_string("status"), "ok", "{}", d.to_string());
    // The delete's answer says nothing about A.
    assert!(!d.to_string().contains(&a), "{}", d.to_string());

    // TODAY: A can't run at all any more.
    let r = c.call("automations", "run_now", &[("id", &a), ("data", "")]).json();
    let text = if r.get_string("status") == "ok" {
        let run = wait(&mut c, &r.get_object("data").get_string("id"));
        assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
        assert_ne!(step(&run, 0).get_string("status"), "ok", "A's own step ran: {}", run.to_string());
        run.to_string()
    } else {
        r.to_string()
    };
    assert!(text.contains("On failure: there is no automation"), "{}", text);
}

// ------------------------------------------------------------ AUTO-T07

/// AUTO-T07: deleting an automation while one of its runs is going cancels
/// the run, and (with its history) leaves no runs folder behind: the run's
/// last write used to bring `runs/<id>/` back as an orphan.
#[test]
fn t07_delete_cancels_a_run_in_progress_and_no_runs_folder_comes_back() {
    let inst = start();
    let mut c = inst.login_admin();
    let a = save(&mut c, &json!({"name": "Slow", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "sleep", "params": {"ms": 3000}}},
        {"id": "s2", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let rid = run_now(&mut c, &a, "");
    wait_running(&mut c, &rid);

    let d = delete(&mut c, &a, true);
    assert_eq!(d.get_string("status"), "ok", "{}", d.to_string());
    assert!(d.get_object("data").get_boolean("runs_deleted"), "{}", d.to_string());

    // The sleeping step ends after 3 s; give the run time to write.
    std::thread::sleep(Duration::from_secs(5));
    let folder = inst.data_dir().join("runs").join(&a);
    assert!(!folder.exists(), "an orphan runs folder came back: {:?}",
        std::fs::read_dir(&folder).map(|d| d.flatten().map(|e| e.file_name()).collect::<Vec<_>>()).unwrap_or_default());
    let r = c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid)).json();
    assert_eq!(r.get_string("status"), "err", "the run is still findable: {}", r.to_string());
}

/// AUTO-T07, keeping the history: the run in progress ends `cancelled`
/// and its second step never runs.
#[test]
fn t07_delete_keeping_history_cancels_the_run_and_keeps_its_record() {
    let inst = start();
    let mut c = inst.login_admin();
    let a = save(&mut c, &json!({"name": "Slow", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "sleep", "params": {"ms": 2000}}},
        {"id": "s2", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let rid = run_now(&mut c, &a, "");
    wait_running(&mut c, &rid);
    let d = delete(&mut c, &a, false);
    assert_eq!(d.get_string("status"), "ok", "{}", d.to_string());
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "cancelled", "{}", run.to_string());
    assert_eq!(step(&run, 1).get_string("status"), "skipped", "{}", run.to_string());
}

// ------------------------------------------------------------ AUTO-T14 / T47

/// A folder of incompressible data big enough that zipping it takes well
/// over a second.
fn big_folder(dir: &std::path::Path, mb: usize) {
    std::fs::create_dir_all(dir).unwrap();
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut buf = vec![0u8; 1 << 20];
    for f in 0..(mb / 16) {
        let mut out = Vec::with_capacity(16 << 20);
        for _ in 0..16 {
            for b in buf.iter_mut() {
                // xorshift: fast, and deflate can't shrink it.
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                *b = x as u8;
            }
            out.extend_from_slice(&buf);
        }
        std::fs::write(dir.join(format!("part-{}.bin", f)), &out).unwrap();
    }
}

/// AUTO-T14 and AUTO-T47, expected-fail. A command step that times out
/// keeps working in the background: the engine stops waiting
/// (engine/run.rs call_as_owner, recv_timeout) but the worker thread runs
/// on. For the backup recipe that means a zip step "fails" at its timeout
/// and the .zip still lands later. When fixed: assert no zip appears.
#[test]
fn known_bug_t14_t47_a_timed_out_zip_step_still_writes_its_zip() {
    let inst = start();
    let mut c = inst.login_admin();
    let work = inst.dir.join("tmp").join("t14");
    let src = work.join("Documents");
    big_folder(&src, 256);
    let dest = work.join("backup.zip");
    let a = save(&mut c, &json!({"name": "Back up my documents", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "timeout_secs": 1, "params": {"lib": "automations", "ctl": "actions", "cmd": "zip",
            "params": {"srcdir": esc(&src), "destfile": esc(&dest)}}}]}));
    let t0 = Instant::now();
    let run = { let r = run_now(&mut c, &a, ""); wait(&mut c, &r) };
    assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
    let e = step(&run, 0).get_string("error");
    assert!(e.contains("Timed out after 1 s"), "{}", e);
    if dest.exists() {
        // This machine zipped 256 MB within the timeout: the test can't
        // show anything here.
        eprintln!("t14: the zip finished inside 1 s ({:?}); nothing to show", t0.elapsed());
        return;
    }
    // TODAY: the zip keeps going and lands.
    wait_until("the zip to land after its step failed", 120, || dest.is_file());
    assert!(std::fs::metadata(&dest).unwrap().len() > 100 << 20);
}

// ------------------------------------------------------------ AUTO-T89

/// AUTO-T89: with "automations.failed" switched off in Alert settings, a
/// failed run raises no alert, and the run itself still ends as usual.
#[test]
fn t89_a_switched_off_alert_kind_raises_nothing() {
    let inst = start();
    if !inst.dir.join("data").join("app").join("_ASSETS").join("alerts-sw.js").is_file() {
        eprintln!("t89: this Newbound has no Alerts; nothing to check");
        return;
    }
    let mut c = inst.login_admin();
    let k = c.exec_cmd("app", "alerts", "set_kind", r#"{"kind":"automations.failed","on":false}"#).json();
    assert_eq!(k.get_string("status"), "ok", "{}", k.to_string());
    assert!(!k.get_object("data").get_boolean("on"));
    let a = save(&mut c, &json!({"name": "Nightly backup", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "fail", "params": {"msg": "The disk is full."}}}]}));
    let run = { let r = run_now(&mut c, &a, ""); wait(&mut c, &r) };
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(step(&run, 0).get_string("error"), "The disk is full.", "{}", run.to_string());

    // Give a (wrong) alert time to land, then look.
    std::thread::sleep(Duration::from_secs(2));
    let file = inst.dir.join("runtime").join("app").join("alerts").join("recent.json");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(!text.contains("automations.failed"), "an alert was raised: {}", text);

    // Switched back on, the next failed run raises one.
    ok(&c.exec_cmd("app", "alerts", "set_kind", r#"{"kind":"automations.failed","on":true}"#));
    { let r = run_now(&mut c, &a, ""); wait(&mut c, &r) };
    wait_until("the alert", 10, || std::fs::read_to_string(&file).unwrap_or_default().contains("automations.failed"));
}
