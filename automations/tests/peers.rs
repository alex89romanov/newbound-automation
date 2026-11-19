//! Steps on another peer (1-FOUNDATION F9): P01-P03.
//!
//! These instances run the Peers app, whose LAN discovery broadcasts to
//! UDP 255.255.255.255:5770 and talks to whatever holds 5770 on this
//! machine. So they never run by default (`#[ignore]`), and when asked to,
//! they refuse unless the test process can see no network but loopback.
//! On Linux, run them in a fresh user + network namespace:
//!
//!     unshare -rn sh -c 'ip link set lo up && \
//!       AUTOMATIONS_TEST_HOST=/path/to/host cargo test --offline --release \
//!       --features=serde_support --test peers -- --ignored'
//!
//! Two instances are linked by address only: each lists the other's device
//! id as a user (groups admin, address 127.0.0.1, its P2P port), then one
//! connects with peer.service.tcp_connect.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::time::{Duration, Instant};

const PORT_A: u16 = 40101;
const PORT_B: u16 = 40102;

/// Refuses to run unless the only network interface is loopback.
fn require_isolation() {
    // /proc/self/net/dev lists the interfaces of this process's network
    // namespace (/sys/class/net would show the host's).
    let mut names: Vec<String> = std::fs::read_to_string("/proc/self/net/dev")
        .map(|t| t.lines().skip(2).filter_map(|l| l.split(':').next()).map(|n| n.trim().to_string()).collect())
        .unwrap_or_default();
    names.sort();
    assert_eq!(names, vec!["lo".to_string()],
        "the peer tests start instances with LAN discovery; run them in a network namespace that has only loopback (see the top of tests/peers.rs)");
}

fn ok(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

fn device_id(c: &mut Client) -> String {
    ok(&c.get("/app/deviceid")).get_string("msg")
}

/// Lists `other` (id, name, P2P port) as a peer user in groups admin.
fn add_peer(c: &mut Client, id: &str, name: &str, port: u16) {
    let body = format!(r#"{{"id":"{}","displayname":"{}","password":"{}","groups":["admin"],"keepalive":true,"address":"127.0.0.1","port":{}}}"#,
        id, name, random_token(), port);
    ok(&c.post_json("/security/setuser", &body));
}

fn connected(c: &mut Client, id: &str) -> bool {
    let j = ok(&c.get("/peer/peers"));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).any(|p| p.get_string("id") == id && p.try_get_boolean("connected").unwrap_or(false))
}

fn wait_for(what: &str, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    while !f() {
        assert!(Instant::now() < end, "timed out waiting for {}", what);
        std::thread::sleep(Duration::from_millis(200));
    }
}

fn run_step(c: &mut Client, peer: &str, lib: &str, ctl: &str, cmd: &str) -> DataObject {
    let a = format!(r#"{{"name":"Remote","steps":[{{"id":"s1","kind":"command","peer":"{}","timeout_secs":30,"params":{{"lib":"{}","ctl":"{}","cmd":"{}","params":{{"value":"hi"}}}}}}]}}"#,
        peer, lib, ctl, cmd);
    let r = c.call("automations", "save", &[("automation", &a), ("regenerate_token", "false")]);
    let aid = ok(&r).get_object("data").get_string("id");
    let rid = ok(&c.call("automations", "run_now", &[("id", &aid), ("data", "")])).get_object("data").get_string("id");
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        let run = ok(&c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid))).get_object("data");
        let st = run.get_string("status");
        if st != "running" && st != "queued" {
            return run;
        }
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
#[ignore = "starts instances with LAN discovery; run in an isolated network namespace (see the file header)"]
fn p01_p02_p03_steps_on_another_peer() {
    require_isolation();
    let a = Instance::start_with(&["app", "dev", "security", "automations", "peer"],
        &[("machineid", "peer-a"), ("p2p_port", &PORT_A.to_string())]);
    let b = Instance::start_with(&["app", "dev", "security", "peer"],
        &[("machineid", "peer-b"), ("p2p_port", &PORT_B.to_string())]);
    let mut ca = a.login_admin();
    let mut cb = b.login_admin();
    let ida = device_id(&mut ca);
    let idb = device_id(&mut cb);
    assert_ne!(ida, idb);
    add_peer(&mut ca, &idb, "peer-b", PORT_B);
    add_peer(&mut cb, &ida, "peer-a", PORT_A);
    let r = ca.exec_cmd("peer", "service", "tcp_connect", &format!(r#"{{"uuid":"{}","ipaddr":"127.0.0.1","port":{}}}"#, idb, PORT_B));
    ok(&r);
    wait_for("the link", || connected(&mut ca, &idb));

    // The catalog offers the peer.
    let cat = ok(&ca.call("automations", "catalog", &[])).get_object("data");
    let peers = cat.get_array("peers");
    assert!((0..peers.len()).any(|i| peers.get_object(i).get_string("id") == idb));

    // P01: a command step on the other peer returns its device id.
    let run = run_step(&mut ca, &idb, "app", "app", "deviceid");
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    let s1 = run.get_array("steps").get_object(0);
    assert_eq!(s1.get_string("peer"), idb);
    assert_eq!(s1.get_object("output").get_string("msg"), idb, "{}", s1.to_string());

    // P03: a library the peer doesn't have.
    let run = run_step(&mut ca, &idb, "automations", "test", "echo");
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(run.get_array("steps").get_object(0).get_string("error"), "peer-b doesn't have automations. Install it there first.");

    // P02: the peer goes away; the step fails fast with its name.
    drop(cb);
    drop(b); // stops the server and deletes its folder
    wait_for("the link to drop", || !connected(&mut ca, &idb));
    let t0 = Instant::now();
    let run = run_step(&mut ca, &idb, "app", "app", "deviceid");
    assert_eq!(run.get_string("status"), "failed");
    let e = run.get_array("steps").get_object(0).get_string("error");
    assert!(e.starts_with("peer-b is offline"), "{}", e);
    assert!(t0.elapsed() < Duration::from_secs(10), "it failed fast");
}
