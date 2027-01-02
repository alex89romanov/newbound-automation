//! The pieces together (integration branch): the engine running script,
//! HTTP and MCP steps with secrets from the vault.
//!
//! I01 a script step gets a secret in its environment, an HTTP step posts
//!     the script's output to a local test server; the secret reaches the
//!     script and the server and appears nowhere else (run record, step
//!     log, events, newbound.log, any file of the instance).
//! I02 cancel during a script step: the run ends cancelled and the
//!     script's whole process group is gone.
//! I03 an MCP step against the fake server; a step whose saved fingerprint
//!     no longer matches the tool is refused before any call.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SECRET: &str = "Sw0rdf1sh-42!";

fn start() -> Instance {
    // Never the OS keychain in tests (00-COMMON 9.9).
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

fn ok(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

fn save(c: &mut Client, a: &Value) -> String {
    let r = c.call("automations", "save", &[("automation", &a.to_string()), ("regenerate_token", "false")]);
    ok(&r).get_object("data").get_string("id")
}

fn run_now(c: &mut Client, aid: &str, data: &str) -> String {
    ok(&c.call("automations", "run_now", &[("id", aid), ("data", data)])).get_object("data").get_string("id")
}

fn run_text(c: &mut Client, rid: &str) -> String {
    c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid)).text()
}

fn wait(c: &mut Client, rid: &str) -> DataObject {
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        let t = run_text(c, rid);
        let run = DataObject::from_string(t.trim()).get_object("data");
        let st = run.get_string("status");
        if st != "running" && st != "queued" {
            return run;
        }
        assert!(Instant::now() < end, "run {} did not end: {}", rid, t);
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn step(run: &DataObject, i: usize) -> DataObject {
    run.get_array("steps").get_object(i)
}

/// Every file of the instance that holds `needle` (the vault holds only
/// ciphertext, so nothing at all may hold a secret in plain text).
fn files_containing(dir: &Path, needle: &[u8]) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out) } else { out.push(p) }
            }
        }
    }
    let mut all = Vec::new();
    walk(dir, &mut all);
    all.into_iter().filter(|p| fs::read(p).map(|b| b.windows(needle.len()).any(|w| w == needle)).unwrap_or(false)).collect()
}

/// A one-shot-per-request local HTTP server that records what it receives.
struct TestServer {
    port: u16,
    got: Arc<Mutex<Vec<(String, Vec<u8>)>>>,
}

impl TestServer {
    fn start() -> TestServer {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let got = Arc::new(Mutex::new(Vec::new()));
        let g = got.clone();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let mut s = s;
                let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                // Head, then Content-Length bytes of body.
                let (head, body) = loop {
                    let n = match s.read(&mut tmp) { Ok(0) | Err(_) => break (String::new(), Vec::new()), Ok(n) => n };
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_string();
                        let len = head.lines().find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            if k.eq_ignore_ascii_case("content-length") { v.trim().parse::<usize>().ok() } else { None }
                        }).unwrap_or(0);
                        let mut body = buf[p + 4..].to_vec();
                        while body.len() < len {
                            match s.read(&mut tmp) { Ok(0) | Err(_) => break, Ok(n) => body.extend_from_slice(&tmp[..n]) }
                        }
                        break (head, body);
                    }
                };
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 8\r\nConnection: close\r\n\r\nreceived");
                g.lock().unwrap().push((head, body));
            }
        });
        TestServer { port, got }
    }
}

#[test]
fn i01_a_secret_reaches_the_script_and_the_server_and_nothing_else() {
    let inst = start();
    let mut c = inst.login_admin();
    let r = c.exec_cmd("automations", "vault", "set",
        &json!({"name": "x", "kind": "token", "value": SECRET, "note": "", "nn_sessionid": ""}).to_string());
    ok(&r);
    let server = TestServer::start();

    // Everything that carries live output: the run events and the script's.
    let mut ws = c.websocket();
    // One at a time: core handles each `sub` frame on a thread of its own,
    // and two subs for the same app at once can both create the app's list,
    // so one subscription is lost (newbound_core app/service/init.rs,
    // handle_websocket's "sub "). That made this test flaky on Windows CI.
    ws.send_text(r#"sub {"app":"automations","event":"run"}"#);
    std::thread::sleep(Duration::from_millis(300));
    ws.send_text(r#"sub {"app":"automations","event":"step_output"}"#);
    std::thread::sleep(Duration::from_millis(300));

    let a = save(&mut c, &json!({"name": "Report", "steps": [
        {"id": "s1", "kind": "script", "params": {"shell": "sh",
            "script": "echo \"len=${#AU_TOKEN}\"; echo \"token=$AU_TOKEN\"",
            "env": {"AU_TOKEN": "{{secret:x}}"}}},
        {"id": "s2", "kind": "http", "params": {"method": "POST",
            "url": format!("http://127.0.0.1:{}/hook", server.port),
            "headers": {"Authorization": "Bearer {{secret:x}}", "Content-Type": "text/plain"},
            "body": "{{steps.s1.output.stdout}}"}}]}));
    let rid = run_now(&mut c, &a, "");
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());

    // The script had the secret (its length) and printed it masked.
    let stdout = step(&run, 0).get_object("output").get_string("stdout");
    assert_eq!(stdout, format!("len={}\ntoken=••••(x)\n", SECRET.len()));
    // The server got the script's output as the body and the secret in the
    // header it was meant for.
    let got = server.got.lock().unwrap().clone();
    assert_eq!(got.len(), 1, "one request");
    assert_eq!(String::from_utf8_lossy(&got[0].1), stdout);
    assert!(got[0].0.contains(&format!("Bearer {}", SECRET)), "{}", got[0].0);
    // The run record shows the step input with the secret hidden by name.
    let text = run_text(&mut c, &rid);
    assert!(!text.contains(SECRET), "the run record holds the secret");
    let input = step(&run, 1).get_object("input");
    assert_eq!(input.get_object("headers").get_string("Authorization"), "Bearer ••••(x)");
    assert_eq!(step(&run, 0).get_object("input").get_object("env").get_string("AU_TOKEN"), "••••(x)");

    // Events: the run's and the script's, none with the secret.
    let mut events = Vec::new();
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        let t = ws.recv_text();
        let last = t.contains("\"run\"") && t.contains(&rid) && t.contains("\"status\":\"ok\"") && t.contains("\"step\":null");
        events.push(t);
        if last { break; }
    }
    assert!(events.iter().any(|e| e.contains("step_output")), "a step_output event: {:?}", events);
    assert!(events.iter().all(|e| !e.contains(SECRET)), "an event holds the secret");
    assert!(events.iter().any(|e| e.contains("step_output") && e.contains("token=••••(x)")), "step_output names the mask: {:?}", events);

    // Nothing on disk: the step log, run records, newbound.log, anything.
    let log = fs::read_to_string(inst.data_dir().join("runs").join(&a).join(&rid).join("s1.log")).unwrap();
    assert!(log.contains("token=••••(x)"), "{}", log);
    assert!(!inst.log().contains(SECRET), "newbound.log holds the secret");
    let leaks = files_containing(&inst.dir, SECRET.as_bytes());
    assert!(leaks.is_empty(), "files holding the secret: {:?}", leaks);
}

#[cfg(unix)]
fn group_alive(pgid: i32) -> bool {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe { kill(-pgid, 0) == 0 }
}

#[cfg(unix)]
#[test]
fn i02_cancel_during_a_script_step_kills_its_process_group() {
    let inst = start();
    let mut c = inst.login_admin();
    let a = save(&mut c, &json!({"name": "Long", "steps": [
        {"id": "s1", "kind": "script", "params": {"shell": "sh", "script": "echo $$; sleep 60 & sleep 60; echo never"}},
        {"id": "s2", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let rid = run_now(&mut c, &a, "");
    // The script prints its pid (= its process group) first, to the step log.
    let log = inst.data_dir().join("runs").join(&a).join(&rid).join("s1.log");
    let end = Instant::now() + Duration::from_secs(30);
    let pgid: i32 = loop {
        if let Some(p) = fs::read_to_string(&log).ok().and_then(|t| t.lines().next().and_then(|l| l.trim().parse().ok())) {
            break p;
        }
        assert!(Instant::now() < end, "the script never started");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(group_alive(pgid));
    let r = ok(&c.exec_cmd("automations", "engine", "cancel", &format!(r#"{{"run":"{}"}}"#, rid)));
    assert!(r.get_object("data").get_string("result").contains("stopped"), "{}", r.to_string());
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "cancelled", "{}", run.to_string());
    assert_eq!(step(&run, 1).get_string("status"), "skipped");
    let end = Instant::now() + Duration::from_secs(10);
    while group_alive(pgid) {
        assert!(Instant::now() < end, "process group {} is still alive", pgid);
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// target/<profile>/examples/fake_mcp (session 3's fake MCP server), built
/// when missing or older than its source (as tests/mcp.rs does).
fn fake_bin() -> PathBuf {
    let profile_dir = profile_dir();
    let p = profile_dir.join("examples").join(if cfg!(windows) { "fake_mcp.exe" } else { "fake_mcp" });
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("support").join("fake_mcp.rs");
    let mtime = |f: &Path| fs::metadata(f).and_then(|m| m.modified()).ok();
    if !matches!((mtime(&p), mtime(&src)), (Some(b), Some(s)) if b >= s) {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut cmd = Command::new(cargo);
        cmd.current_dir(env!("CARGO_MANIFEST_DIR")).args(["build", "--features=serde_support", "--example", "fake_mcp"]);
        if profile_dir.file_name().map(|n| n == "release").unwrap_or(false) {
            cmd.arg("--release");
        }
        assert!(cmd.status().expect("cargo").success(), "could not build the fake MCP server");
    }
    p
}

fn mcp(c: &mut Client, cmd: &str, args: Value) -> Value {
    let r = c.exec_cmd("automations", "mcp", cmd, &args.to_string());
    let v: Value = serde_json::from_str(r.text().trim()).unwrap();
    assert_eq!(v["status"], json!("ok"), "{}", r.text());
    v
}

#[test]
fn i03_mcp_steps_and_a_changed_fingerprint() {
    let inst = start();
    let mut c = inst.login_admin();
    let added = mcp(&mut c, "add_server", json!({"server": {"name": "Fake", "transport": "stdio",
        "command": fake_bin().to_string_lossy(), "args": ["stdio"]}, "nn_sessionid": ""}));
    let server = added["id"].as_str().unwrap().to_string();
    let tools = mcp(&mut c, "tools", json!({"server": server, "refresh": true}));
    let echo = tools["tools"].as_array().unwrap().iter().find(|t| t["name"] == json!("echo")).expect("echo").clone();
    let fp = echo["fingerprint"].as_str().unwrap().to_string();

    // The catalog offers every step kind now.
    let cat = ok(&c.call("automations", "catalog", &[])).get_object("data");
    let kinds = cat.get_array("steps");
    for k in 0..kinds.len() {
        assert!(kinds.get_object(k).get_boolean("available"), "{}", kinds.get_object(k).to_string());
    }

    let a = save(&mut c, &json!({"name": "Ask", "steps": [
        {"id": "s1", "kind": "mcp", "params": {"server": server, "tool": "echo",
            "args": {"message": "hi {{trigger.data.n}}"}, "fingerprint": fp}},
        {"id": "s2", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
            "params": {"value": "{{steps.s1.output.text}}"}}}]}));
    let rid = run_now(&mut c, &a, r#"{"n":5}"#);
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert!(step(&run, 1).get_object("output").get_object("data").get_string("value").contains("hi 5"), "{}", run.to_string());

    // A step saved against another version of the tool is refused.
    let b = save(&mut c, &json!({"name": "Stale", "steps": [
        {"id": "s1", "kind": "mcp", "params": {"server": server, "tool": "echo",
            "args": {"message": "x"}, "fingerprint": "0".repeat(64)}}]}));
    let rid = run_now(&mut c, &b, "");
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "failed");
    let e = step(&run, 0).get_string("error");
    assert!(e.contains("changed since this automation was saved"), "{}", e);

    // An MCP step without a tool is refused at save.
    let r = c.call("automations", "save", &[("automation", &json!({"name": "Bad", "steps": [
        {"id": "s1", "kind": "mcp", "params": {"server": server}}]}).to_string()), ("regenerate_token", "false")]);
    assert!(r.json().get_string("msg").contains("needs the tool"), "{}", r.text());
}

fn mcp_raw(c: &mut Client, cmd: &str, args: Value) -> Value {
    let r = c.exec_cmd("automations", "mcp", cmd, &args.to_string());
    serde_json::from_str(r.text().trim()).unwrap()
}

/// MCP connection errors are a plain sentence in msg (and in servers'
/// last_error), with the raw transport text in detail.
#[test]
fn i04_mcp_connection_errors_are_sentences_with_detail() {
    let inst = start();
    let mut c = inst.login_admin();
    // A port nothing listens on.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let url = format!("http://127.0.0.1:{}/mcp", port);
    let added = mcp(&mut c, "add_server", json!({"server": {"name": "QA remote", "transport": "http", "url": url}, "nn_sessionid": ""}));
    let id = added["id"].as_str().unwrap().to_string();
    let want = format!("Couldn't reach {}: nothing is listening there.", url);
    for (cmd, args) in [("connect", json!({"id": id})), ("tools", json!({"server": id, "refresh": true}))] {
        let r = mcp_raw(&mut c, cmd, args);
        assert_eq!(r["status"], json!("err"), "{}", r);
        assert_eq!(r["msg"], json!(want), "{}: {}", cmd, r);
        let detail = r["detail"].as_str().unwrap_or("");
        assert!(detail.contains("when send initialize request") && detail.to_lowercase().contains("refused"), "{}: {}", cmd, detail);
    }
    let all = mcp(&mut c, "servers", json!({}));
    let st = &all["servers"].as_array().unwrap().iter().find(|s| s["id"] == json!(id)).unwrap()["status"];
    assert_eq!(st["last_error"], json!(want), "{}", st);
    assert!(st["last_error_detail"].as_str().unwrap().to_lowercase().contains("refused"), "{}", st);

    // An MCP step against it fails with the sentence.
    let a = save(&mut c, &json!({"name": "Remote tool", "steps": [{"id": "s1", "kind": "mcp",
        "params": {"server": id, "tool": "echo", "args": {}}}]}));
    let rid = run_now(&mut c, &a, "");
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "failed");
    assert_eq!(step(&run, 0).get_string("error"), want);

    // A stdio server that exits: its command and first stderr line.
    #[cfg(unix)]
    {
        let added = mcp(&mut c, "add_server", json!({"server": {"name": "Crashy", "transport": "stdio", "command": "sh",
            "args": ["-c", "echo 'boom: missing config file' >&2; exit 3"]}, "nn_sessionid": ""}));
        let r = mcp_raw(&mut c, "connect", json!({"id": added["id"]}));
        assert_eq!(r["msg"], json!("sh stopped: boom: missing config file."), "{}", r);
        // The raw transport text depends on timing: "connection closed" when the
        // server exits while the client waits for its answer, "Broken pipe" when it
        // is already gone as the initialize request is sent. The sentence is the same.
        let detail = r["detail"].as_str().unwrap();
        assert!(detail.contains("connection closed") || detail.contains("Broken pipe"), "{}", r);
    }
}
