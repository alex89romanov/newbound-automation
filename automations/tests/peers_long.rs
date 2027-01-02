//! Steps on another machine, past the short cases (test campaign phase 2):
//! AUTO-T78 (a step on B that runs longer than core's 120 s limit for one
//! peer call), AUTO-T79 (Cancel while B's script runs) and AUTO-T81 (B no
//! longer lets this device in).
//!
//! Like tests/peers.rs these start instances with LAN discovery, so they
//! are `#[ignore]` and refuse to run outside a network namespace that has
//! only loopback:
//!
//!     unshare -rn sh -c 'ip link set lo up && \
//!       AUTOMATIONS_TEST_HOST=/path/to/host cargo test --offline --release \
//!       --features=serde_support --test peers_long -- --ignored'
//!
//! Linux only (CI runs it in the peer job). It takes about three minutes:
//! the long step waits out core's limit on purpose.
#![allow(dead_code)]

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::json;
use std::time::{Duration, Instant};

// Each test has its own pair of P2P ports, so they can run side by side.

fn require_isolation() {
    let mut names: Vec<String> = std::fs::read_to_string("/proc/self/net/dev")
        .map(|t| t.lines().skip(2).filter_map(|l| l.split(':').next()).map(|n| n.trim().to_string()).collect())
        .unwrap_or_default();
    names.sort();
    assert_eq!(names, vec!["lo".to_string()],
        "this test starts instances with LAN discovery; run it in a network namespace that has only loopback (see the top of tests/peers_long.rs)");
}

fn add_peer(c: &mut Client, id: &str, name: &str, port: u16, groups: &[&str]) {
    let body = json!({"id": id, "displayname": name, "password": random_token(), "groups": groups,
        "keepalive": true, "address": "127.0.0.1", "port": port});
    ok(&c.post_json("/security/setuser", &body.to_string()));
}

fn connected(c: &mut Client, id: &str) -> bool {
    let j = ok(&c.get("/peer/peers"));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).any(|p| p.get_string("id") == id && p.try_get_boolean("connected").unwrap_or(false))
}

/// Waits for the run to end, up to `secs`.
fn wait_long(c: &mut Client, rid: &str, secs: u64) -> ndata::dataobject::DataObject {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        let r = get_run(c, rid);
        let st = r.get_string("status");
        if st != "running" && st != "queued" {
            return r;
        }
        assert!(Instant::now() < end, "run {} did not end in {} s: {}", rid, secs, r.to_string());
        std::thread::sleep(Duration::from_millis(250));
    }
}

struct Pair {
    a: Instance,
    b: Instance,
    ca: Client,
    cb: Client,
    ida: String,
    idb: String,
    port_a: u16,
}

fn pair(port_a: u16) -> Pair {
    let port_b = port_a + 1;
    require_isolation();
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    let apps = ["app", "dev", "security", "automations", "peer"];
    let a = Instance::start_with(&apps, &[("machineid", "peer-a"), ("p2p_port", &port_a.to_string())]);
    let b = Instance::start_with(&apps, &[("machineid", "peer-b"), ("p2p_port", &port_b.to_string())]);
    let mut ca = a.login_admin();
    let mut cb = b.login_admin();
    let ida = ok(&ca.get("/app/deviceid")).get_string("msg");
    let idb = ok(&cb.get("/app/deviceid")).get_string("msg");
    add_peer(&mut ca, &idb, "peer-b", port_b, &["admin"]);
    add_peer(&mut cb, &ida, "peer-a", port_a, &["admin"]);
    ok(&ca.exec_cmd("peer", "service", "tcp_connect", &json!({"uuid": idb, "ipaddr": "127.0.0.1", "port": port_b}).to_string()));
    wait_until("the link", 60, || connected(&mut ca, &idb));
    Pair { a, b, ca, cb, ida, idb, port_a }
}

fn on_b(idb: &str, script: &str, timeout: i64) -> serde_json::Value {
    json!({"name": "On B", "trigger": {"kind": "manual"}, "steps": [
        {"id": "s1", "name": "On B", "kind": "script", "peer": idb, "timeout_secs": timeout,
            "params": {"shell": "sh", "script": script}},
        {"id": "s2", "name": "Back on A", "kind": "command",
            "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "{{steps.s1.output.stdout}}"}}}]})
}

/// AUTO-T78, expected-fail. A script step on B that runs 150 s (its step
/// allows 300 s; the guide allows up to 24 h) fails at about 120 s with
/// core's "SERVICE EXEC TIMEOUT", because one peer.service.exec call gives
/// up after 120 s and closes the P2P link (newbound_core
/// peer/service/exec.rs:93-98). The script on B goes on to the end
/// regardless. When fixed (a start + poll protocol, or a longer limit for
/// this call): assert the run is `ok` with s1's output "finished".
#[test]
#[ignore = "starts instances with LAN discovery; run in an isolated network namespace (see the file header)"]
fn known_bug_t78_a_peer_step_longer_than_120_s_fails_at_the_core_limit() {
    let mut p = pair(40121);
    let done = p.b.dir.join("t78-done.txt");
    let a = save(&mut p.ca, &on_b(&p.idb, &format!("sleep 150; echo finished > '{}'; echo finished", done.display()), 300));
    let t0 = Instant::now();
    let rid = run_now(&mut p.ca, &a, "");
    let run = wait_long(&mut p.ca, &rid, 280);
    let took = t0.elapsed();
    eprintln!("t78: {} after {:?}: {}", run.get_string("status"), took, run.to_string());

    // TODAY: it fails at core's limit, long before its own 300 s.
    assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
    let e = step(&run, 0).get_string("error");
    assert!(e.contains("SERVICE EXEC TIMEOUT"), "{}", e);
    assert!(e.starts_with("On peer-b: ") || e.starts_with("peer-b: "), "{}", e);
    assert!(took >= Duration::from_secs(115) && took < Duration::from_secs(150), "failed after {:?}", took);
    assert_eq!(step(&run, 1).get_string("status"), "skipped");

    // The script on B wasn't stopped: it finishes on its own.
    wait_until("B's script to finish anyway", 60, || done.is_file());

    // The link comes back (keepalive), and a short step on B works again.
    wait_until("the link to come back", 90, || connected(&mut p.ca, &p.idb));
    let a2 = save(&mut p.ca, &on_b(&p.idb, "echo again", 60));
    let r2 = run_now(&mut p.ca, &a2, "");
    let run2 = wait_long(&mut p.ca, &r2, 90);
    assert_eq!(run2.get_string("status"), "ok", "after the timeout: {}", run2.to_string());
}

/// AUTO-T79, expected-fail. Cancel on a run whose step is running on B
/// ends the run here, but B's script runs on: cancel only stops scripts on
/// this device (engine/run.rs cancel_run → scripts::run::cancel_run).
/// When fixed: assert t79-done.txt never appears on B.
#[test]
#[ignore = "starts instances with LAN discovery; run in an isolated network namespace (see the file header)"]
fn known_bug_t79_cancel_does_not_reach_a_script_on_another_machine() {
    let mut p = pair(40123);
    let done = p.b.dir.join("t79-done.txt");
    let a = save(&mut p.ca, &on_b(&p.idb, &format!("sleep 8; echo x > '{}'", done.display()), 60));
    let rid = run_now(&mut p.ca, &a, "");
    wait_until("the step on B to start", 30, || step(&get_run(&mut p.ca, &rid), 0).get_string("status") == "running");
    std::thread::sleep(Duration::from_secs(1));
    ok(&p.ca.exec_cmd("automations", "engine", "cancel", &format!(r#"{{"run":"{}"}}"#, rid)));
    let run = wait_long(&mut p.ca, &rid, 60);
    assert_eq!(run.get_string("status"), "cancelled", "{}", run.to_string());
    // TODAY: B's script carries on and writes its file.
    wait_until("B's script to finish though the run was cancelled", 30, || done.is_file());
}

/// AUTO-T81: when B no longer gives this device admin, a step there fails
/// with "peer-b refused: …" and stops the run, and nothing runs on B.
#[test]
#[ignore = "starts instances with LAN discovery; run in an isolated network namespace (see the file header)"]
fn t81_a_peer_that_no_longer_lets_this_device_in_refuses_the_step() {
    let mut p = pair(40125);
    let ran = p.b.dir.join("t81-ran.txt");
    let a = save(&mut p.ca, &on_b(&p.idb, &format!("echo ran > '{}'; echo ran", ran.display()), 60));
    let rid = run_now(&mut p.ca, &a, "");
    assert_eq!(wait_long(&mut p.ca, &rid, 60).get_string("status"), "ok");
    std::fs::remove_file(&ran).unwrap();

    // B takes this device out of its admin group (still a known peer).
    add_peer(&mut p.cb, &p.ida, "peer-a", p.port_a, &[]);
    let rid = run_now(&mut p.ca, &a, "");
    let run = wait_long(&mut p.ca, &rid, 90);
    eprintln!("t81: {}", run.to_string());
    assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
    let e = step(&run, 0).get_string("error");
    assert!(e.starts_with("peer-b refused") || e.starts_with("On peer-b") || e.contains("peer-b"), "{}", e);
    assert!(!e.contains("SERVICE EXEC TIMEOUT"), "it waited out the core limit: {}", e);
    assert_eq!(step(&run, 1).get_string("status"), "skipped");
    assert!(!ran.exists(), "the script ran on B");
}
