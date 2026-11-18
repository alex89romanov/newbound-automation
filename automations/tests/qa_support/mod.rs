//! Helpers shared by the QA tests (6-QA): tests/qa_*.rs include this with
//! `#[path = "qa_support/mod.rs"] mod qa;` next to `mod common;`.
//!
//! Every value that stands for a secret is generated per test run
//! (`secret_value`), so no real credential is ever used or committed.
#![allow(dead_code)]

use crate::common::*;

use ndata::dataobject::DataObject;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// An instance that never touches the OS keychain (00-COMMON 9.9).
pub fn start_with(config: &[(&str, &str)]) -> Instance {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start_with_config(config)
}

pub fn start() -> Instance {
    start_with(&[])
}

pub fn ok(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

pub fn json_of(r: &Response) -> Value {
    serde_json::from_str(r.text().trim()).unwrap_or_else(|e| panic!("not JSON ({}): {}", e, r.text()))
}

/// Saves an automation (new, or an edit when it has an id); returns its id.
pub fn save(c: &mut Client, a: &Value) -> String {
    save_full(c, a).get_object("data").get_string("id")
}

pub fn save_full(c: &mut Client, a: &Value) -> DataObject {
    ok(&c.call("automations", "save", &[("automation", &a.to_string()), ("regenerate_token", "false")]))
}

pub fn run_now(c: &mut Client, aid: &str, data: &str) -> String {
    ok(&c.call("automations", "run_now", &[("id", aid), ("data", data)])).get_object("data").get_string("id")
}

pub fn set_enabled(c: &mut Client, aid: &str, on: bool) {
    ok(&c.call("automations", "set_enabled", &[("id", aid), ("enabled", if on { "true" } else { "false" })]));
}

pub fn run_text(c: &mut Client, rid: &str) -> String {
    c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid)).text()
}

pub fn get_run(c: &mut Client, rid: &str) -> DataObject {
    ok(&c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid))).get_object("data")
}

/// Waits until the run has ended (any status but running/queued).
pub fn wait(c: &mut Client, rid: &str) -> DataObject {
    let end = Instant::now() + Duration::from_secs(120);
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

/// The automation's runs, newest first.
pub fn runs_of(c: &mut Client, aid: &str) -> Vec<DataObject> {
    let args = format!(r#"{{"automation":"{}","status":null,"limit":500,"before":null}}"#, aid);
    let j = ok(&c.exec_cmd("automations", "runs", "list", &args));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).collect()
}

/// Polls until the automation has at least `n` runs (newest first).
pub fn wait_runs(c: &mut Client, aid: &str, n: usize) -> Vec<DataObject> {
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

pub fn list_row(c: &mut Client, aid: &str) -> DataObject {
    let j = ok(&c.get("/automations/list"));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).find(|r| r.get_string("id") == aid).expect("in the list")
}

pub fn step(run: &DataObject, i: usize) -> DataObject {
    run.get_array("steps").get_object(i)
}

pub fn wait_until(what: &str, secs: u64, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !f() {
        assert!(Instant::now() < end, "timed out waiting for {}", what);
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// A throwaway value that stands for a secret: random, with characters that
/// change under base64 and URL encoding, so every encoded form differs.
pub fn secret_value() -> String {
    let t = random_token();
    format!("Qa{}+/={}", &t[..14], &t[14..28])
}

pub fn vault_set(c: &mut Client, name: &str, value: &str) {
    let args = serde_json::json!({"name": name, "kind": "token", "value": value, "note": "", "nn_sessionid": ""});
    ok(&c.exec_cmd("automations", "vault", "set", &args.to_string()));
}

// ------------------------------------------------------------ secret forms

pub fn base64(input: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut s = String::new();
    for c in input.chunks(3) {
        let n = ((c[0] as u32) << 16) | ((*c.get(1).unwrap_or(&0) as u32) << 8) | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(alphabet[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else if pad {
                s.push('=');
            }
        }
    }
    s
}

const B64_STD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const B64_URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The plain value and every encoded form the redaction promises to hide
/// (00-COMMON 4.5: base64 and URL-encoded), as byte needles.
pub fn secret_forms(value: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        ("plain".into(), value.as_bytes().to_vec()),
        ("base64".into(), base64(value.as_bytes(), B64_STD, true).into_bytes()),
        ("base64url".into(), base64(value.as_bytes(), B64_URL, false).into_bytes()),
        ("url-encoded".into(), encode(value).into_bytes()),
    ]
}

/// Every file under `dir` (symlinks followed) holding any form of `value`,
/// as "path (form)".
pub fn leaks(dir: &Path, value: &str) -> Vec<String> {
    let forms = secret_forms(value);
    let mut out = Vec::new();
    for p in all_files(dir) {
        if let Ok(b) = fs::read(&p) {
            for (name, needle) in &forms {
                if b.windows(needle.len()).any(|w| w == needle.as_slice()) {
                    out.push(format!("{} ({})", p.display(), name));
                }
            }
        }
    }
    out
}

/// Text that holds any form of `value`: the names of the forms found.
pub fn forms_in(text: &str, value: &str) -> Vec<String> {
    secret_forms(value)
        .into_iter()
        .filter(|(_, n)| text.as_bytes().windows(n.len()).any(|w| w == n.as_slice()))
        .map(|(f, _)| f)
        .collect()
}

pub fn all_files(dir: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if fs::metadata(&p).map(|m| m.is_dir()).unwrap_or(false) {
                    walk(&p, out)
                } else {
                    out.push(p)
                }
            }
        }
    }
    let mut v = Vec::new();
    walk(dir, &mut v);
    v.sort();
    v
}

// ------------------------------------------------------------ local fakes

/// A local stand-in for a chat service's incoming webhook: records each
/// request (head, body) and answers 200 "received".
pub struct FakeChat {
    pub port: u16,
    pub got: Arc<Mutex<Vec<(String, Vec<u8>)>>>,
}

impl FakeChat {
    pub fn start() -> FakeChat {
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
                let (head, body) = loop {
                    let n = match s.read(&mut tmp) {
                        Ok(0) | Err(_) => break (String::new(), Vec::new()),
                        Ok(n) => n,
                    };
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_string();
                        let len = head
                            .lines()
                            .find_map(|l| {
                                let (k, v) = l.split_once(':')?;
                                if k.eq_ignore_ascii_case("content-length") { v.trim().parse::<usize>().ok() } else { None }
                            })
                            .unwrap_or(0);
                        let mut body = buf[p + 4..].to_vec();
                        while body.len() < len {
                            match s.read(&mut tmp) {
                                Ok(0) | Err(_) => break,
                                Ok(n) => body.extend_from_slice(&tmp[..n]),
                            }
                        }
                        break (head, body);
                    }
                };
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 8\r\nConnection: close\r\n\r\nreceived");
                g.lock().unwrap().push((head, body));
            }
        });
        FakeChat { port, got }
    }

    pub fn requests(&self) -> Vec<(String, Vec<u8>)> {
        self.got.lock().unwrap().clone()
    }
}

/// target/<profile>/examples/fake_mcp (session 3's fake MCP server), built
/// when missing or older than its source.
pub fn fake_mcp_bin() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let profile_dir = exe.parent().unwrap().parent().unwrap().to_path_buf();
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

// ------------------------------------------------------------ processes

#[cfg(unix)]
extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

/// True while any process of group `pgid` is alive.
#[cfg(unix)]
pub fn group_alive(pgid: i32) -> bool {
    unsafe { kill(-pgid, 0) == 0 }
}

/// Kills a whole process group (test cleanup).
#[cfg(unix)]
pub fn kill_group(pgid: i32) {
    unsafe {
        kill(-pgid, 9);
    }
}

/// Kills a process group when dropped, so a failed assertion never leaves a
/// test's script running.
#[cfg(unix)]
pub struct GroupGuard(pub i32);

#[cfg(unix)]
impl Drop for GroupGuard {
    fn drop(&mut self) {
        if self.0 > 1 {
            kill_group(self.0);
        }
    }
}

/// Reads the first line of a file as a number (a script's `echo $$`).
pub fn wait_first_line_number(path: &Path, secs: u64) -> i32 {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(p) = fs::read_to_string(path).ok().and_then(|t| t.lines().next().and_then(|l| l.trim().parse().ok())) {
            return p;
        }
        assert!(Instant::now() < end, "{} never got its first line", path.display());
        std::thread::sleep(Duration::from_millis(50));
    }
}
