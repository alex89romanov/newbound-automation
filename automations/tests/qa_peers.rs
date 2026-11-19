//! QA Q2 (6-QA): across machines. A webhook on A starts a run whose
//! script step runs on B (`peer`), then a command step on A uses B's
//! output. Then B stops: the next run fails fast, naming B.
//!
//! These instances run the Peers app, whose LAN discovery talks to whatever
//! holds UDP 5770 on this machine (00-COMMON 9.8). So the test never runs by
//! default (`#[ignore]`), and when asked to, it refuses unless the process
//! sees no network but loopback. On Linux:
//!
//!     unshare -rn sh -c 'ip link set lo up && \
//!       AUTOMATIONS_TEST_HOST=/path/to/host cargo test --offline --release \
//!       --features=serde_support --test qa_peers -- --ignored'

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::json;
use std::time::{Duration, Instant};

// Not the ports tests/peers.rs uses, so both can run in one namespace.
const PORT_A: u16 = 40111;
const PORT_B: u16 = 40112;

fn require_isolation() {
    let mut names: Vec<String> = std::fs::read_to_string("/proc/self/net/dev")
        .map(|t| t.lines().skip(2).filter_map(|l| l.split(':').next()).map(|n| n.trim().to_string()).collect())
        .unwrap_or_default();
    names.sort();
    assert_eq!(names, vec!["lo".to_string()],
        "this test starts instances with LAN discovery; run it in a network namespace that has only loopback (see the top of tests/qa_peers.rs)");
}

fn add_peer(c: &mut Client, id: &str, name: &str, port: u16) {
    let body = json!({"id": id, "displayname": name, "password": random_token(), "groups": ["admin"],
        "keepalive": true, "address": "127.0.0.1", "port": port});
    ok(&c.post_json("/security/setuser", &body.to_string()));
}

fn connected(c: &mut Client, id: &str) -> bool {
    let j = ok(&c.get("/peer/peers"));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).any(|p| p.get_string("id") == id && p.try_get_boolean("connected").unwrap_or(false))
}

fn fire(inst: &Instance, aid: &str, token: &str, body: &str) -> String {
    let r = inst.client().request("POST", &format!("/automations/webhook?id={}", aid),
        &[("Content-Type", "application/json"), ("X-Automations-Token", token)], Some(body.as_bytes()));
    assert_eq!(r.status, 202, "{}", r.text());
    r.json().get_string("run")
}

#[test]
#[ignore = "starts instances with LAN discovery; run in an isolated network namespace (see the file header)"]
fn q2_webhook_on_a_runs_a_script_on_b_then_b_goes_away() {
    require_isolation();
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    let apps = ["app", "dev", "security", "automations", "peer"];
    let a = Instance::start_with(&apps, &[("machineid", "peer-a"), ("p2p_port", &PORT_A.to_string())]);
    let b = Instance::start_with(&apps, &[("machineid", "peer-b"), ("p2p_port", &PORT_B.to_string())]);
    let mut ca = a.login_admin();
    let mut cb = b.login_admin();
    let ida = ok(&ca.get("/app/deviceid")).get_string("msg");
    let idb = ok(&cb.get("/app/deviceid")).get_string("msg");
    add_peer(&mut ca, &idb, "peer-b", PORT_B);
    add_peer(&mut cb, &ida, "peer-a", PORT_A);
    ok(&ca.exec_cmd("peer", "service", "tcp_connect", &json!({"uuid": idb, "ipaddr": "127.0.0.1", "port": PORT_B}).to_string()));
    wait_until("the link", 60, || connected(&mut ca, &idb));

    let hook = save_full(&mut ca, &json!({"name": "Across machines", "trigger": {"kind": "webhook"}, "steps": [
        {"id": "s1", "name": "On B", "kind": "script", "peer": idb, "timeout_secs": 60, "params": {"shell": "sh",
            "script": "echo \"order $ORDER on $(pwd)\"", "env": {"ORDER": "{{trigger.body.order}}"}}},
        {"id": "s2", "name": "Back on A", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
            "params": {"value": "A got: {{steps.s1.output.stdout}}"}}}]}));
    let (aid, token) = (hook.get_object("data").get_string("id"), hook.get_string("token"));

    let rid = fire(&a, &aid, &token, r#"{"order":17}"#);
    let run = wait(&mut ca, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(run.get_object("trigger").get_string("kind"), "webhook");
    let s1 = step(&run, 0);
    assert_eq!(s1.get_string("peer"), idb);
    // The script ran in B's folder, not A's.
    let out = s1.get_object("output").get_string("stdout");
    let b_dir = b.dir.file_name().unwrap().to_string_lossy().to_string();
    let a_dir = a.dir.file_name().unwrap().to_string_lossy().to_string();
    assert!(out.starts_with("order 17 on ") && out.contains(&b_dir) && !out.contains(&a_dir), "{}", out);
    assert_eq!(step(&run, 1).get_object("output").get_object("data").get_string("value"), format!("A got: {}", out));
    assert!(step(&run, 1).get_property("peer").is_null(), "step 2 ran on A");

    // B stops: the next run fails fast with B's name, and A's step after it
    // never runs.
    drop(cb);
    drop(b);
    wait_until("the link to drop", 60, || !connected(&mut ca, &idb));
    let t0 = Instant::now();
    let rid = fire(&a, &aid, &token, r#"{"order":18}"#);
    let run = wait(&mut ca, &rid);
    assert_eq!(run.get_string("status"), "failed", "{}", run.to_string());
    let e = step(&run, 0).get_string("error");
    assert!(e.starts_with("peer-b is offline"), "{}", e);
    assert_eq!(step(&run, 1).get_string("status"), "skipped");
    assert!(t0.elapsed() < Duration::from_secs(10), "it failed fast ({:?})", t0.elapsed());
}
