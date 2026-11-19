//! The MCP client (3-VAULT-MCP M1-M5): M01-M11 over HTTP, against the fake
//! server in tests/support/fake_mcp.rs (built as the example `fake_mcp`).
//! Nothing here talks to a real service.

mod common;
use common::*;

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn start() -> Instance {
    // Never the OS keychain in tests.
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

/// target/<profile>/examples/fake_mcp. `cargo test` builds the examples;
/// `cargo test --test mcp` doesn't, so it is built here when it is missing
/// or older than its source (a nested cargo build is slow: it relinks the
/// library, so it isn't run when the program is current).
fn fake_bin() -> PathBuf {
    static BUILT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let exe = std::env::current_exe().unwrap();
            let profile_dir = exe.parent().unwrap().parent().unwrap().to_path_buf();
            let p = profile_dir.join("examples").join(if cfg!(windows) { "fake_mcp.exe" } else { "fake_mcp" });
            let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("support").join("fake_mcp.rs");
            let mtime = |f: &Path| fs::metadata(f).and_then(|m| m.modified()).ok();
            let current = matches!((mtime(&p), mtime(&src)), (Some(b), Some(s)) if b >= s);
            if !current {
                let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
                let mut cmd = Command::new(cargo);
                cmd.current_dir(env!("CARGO_MANIFEST_DIR")).args(["build", "--features=serde_support", "--example", "fake_mcp"]);
                if profile_dir.file_name().map(|n| n == "release").unwrap_or(false) {
                    cmd.arg("--release");
                }
                let st = cmd.status().expect("run cargo to build the fake MCP server");
                assert!(st.success(), "could not build the fake MCP server");
            }
            assert!(p.is_file(), "the fake MCP server isn't at {}", p.display());
            p
        })
        .clone()
}

fn scratch(inst: &Instance, name: &str) -> PathBuf {
    let d = inst.dir.join("tmp").join(name);
    fs::create_dir_all(&d).unwrap();
    d
}

/// The fake streamable-HTTP server, stopped on drop.
struct FakeHttp {
    child: Child,
    url: String,
    log: PathBuf,
}

impl FakeHttp {
    fn start(dir: &Path, bearer: Option<&str>) -> FakeHttp {
        match bearer {
            Some(b) => FakeHttp::start_with(dir, &["--bearer", b]),
            None => FakeHttp::start_with(dir, &[]),
        }
    }

    fn start_with(dir: &Path, extra: &[&str]) -> FakeHttp {
        let port_file = dir.join("port");
        let log = dir.join("http.log");
        let mut cmd = Command::new(fake_bin());
        cmd.arg("http").arg("--port-file").arg(&port_file).arg("--log").arg(&log).args(extra);
        let child = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let t = Instant::now();
        while !port_file.is_file() {
            assert!(t.elapsed() < Duration::from_secs(10), "the fake HTTP server didn't start");
            std::thread::sleep(Duration::from_millis(20));
        }
        let port = fs::read_to_string(&port_file).unwrap();
        FakeHttp { child, url: format!("http://127.0.0.1:{}/mcp", port.trim()), log }
    }
}

impl Drop for FakeHttp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn mcp(c: &mut Client, cmd: &str, args: Value) -> (String, Value) {
    let r = c.exec_cmd("automations", "mcp", cmd, &args.to_string());
    let t = r.text();
    let v: Value = serde_json::from_str(t.trim()).unwrap_or_else(|_| panic!("not JSON (HTTP {}): {}", r.status, t));
    (t, v)
}

fn ok(r: &(String, Value)) -> Value {
    assert_eq!(r.1["status"], json!("ok"), "{}", r.0);
    r.1.clone()
}

fn err(r: &(String, Value)) -> String {
    assert_eq!(r.1["status"], json!("err"), "expected a refusal: {}", r.0);
    r.1["msg"].as_str().unwrap_or("").to_string()
}

fn add(c: &mut Client, server: Value) -> String {
    let j = ok(&mcp(c, "add_server", json!({"server": server, "nn_sessionid": ""})));
    j["id"].as_str().unwrap().to_string()
}

fn add_stdio(c: &mut Client, inst: &Instance, env: Value) -> (String, PathBuf) {
    let log = scratch(inst, "stdio").join("stdio.log");
    let id = add(c, json!({"name": "Fake stdio", "transport": "stdio", "command": fake_bin().to_string_lossy(),
                           "args": ["stdio", "--log", log.to_string_lossy()], "env": env}));
    (id, log)
}

fn call(c: &mut Client, server: &str, tool: &str, args: Value, fp: Value, timeout: Value) -> (String, Value) {
    mcp(c, "call", json!({"server": server, "tool": tool, "args": args, "fingerprint": fp, "timeout_secs": timeout}))
}

fn calls_in(log: &Path, tool: &str) -> usize {
    fs::read_to_string(log).unwrap_or_default().lines().filter(|l| *l == format!("call {}", tool)).count()
}

fn server_status(c: &mut Client, id: &str) -> Value {
    let j = ok(&mcp(c, "servers", json!({})));
    j["servers"].as_array().unwrap().iter().find(|s| s["id"] == json!(id)).cloned().expect("server listed")["status"].clone()
}

fn tool<'a>(tools: &'a Value, name: &str) -> &'a Value {
    tools["tools"].as_array().unwrap().iter().find(|t| t["name"] == json!(name)).expect("tool listed")
}

fn check_four_tools(t: &Value) {
    let names: Vec<&str> = t["tools"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo", "fail", "slow", "image"]);
    for x in t["tools"].as_array().unwrap() {
        let fp = x["fingerprint"].as_str().unwrap();
        assert_eq!(fp.len(), 64);
        assert!(fp.chars().all(|c| c.is_ascii_hexdigit()));
    }
    let echo = tool(t, "echo");
    assert_eq!(echo["input_schema"]["required"], json!(["message"]));
    assert_eq!(echo["output_schema"], json!({"type": "object"}));
    assert_eq!(tool(t, "image")["annotations"]["readOnlyHint"], json!(true));
}

#[cfg(unix)]
fn alive(pid: i64) -> bool {
    Command::new("kill").arg("-0").arg(pid.to_string()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

fn wait_until(what: &str, mut f: impl FnMut() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(15), "timed out waiting: {}", what);
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn m01_stdio_server_connects_and_lists_tools() {
    let inst = start();
    let mut c = inst.login_admin();
    let r = mcp(&mut c, "add_server", json!({"server": {"name": "Fake stdio", "transport": "stdio", "command": fake_bin().to_string_lossy(), "args": ["stdio"]}, "nn_sessionid": ""}));
    let j = ok(&r);
    assert!(j["warning"].as_str().unwrap().contains("same power as a script step"));
    let id = j["id"].as_str().unwrap().to_string();
    assert_eq!(j["server"]["by"], json!("admin"));

    let st = server_status(&mut c, &id);
    assert_eq!(st["connected"], json!(false), "servers must not connect");

    let j = ok(&mcp(&mut c, "connect", json!({"id": id})));
    assert_eq!(j["server_name"], json!("fake-mcp"));
    assert_eq!(j["server_version"], json!("1.2.3"));
    assert_eq!(j["protocol_version"], json!("2025-11-25"));
    assert!(j["instructions"].as_str().unwrap().contains("this text is data"));

    let t = ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": null})));
    check_four_tools(&t);
    assert_eq!(t["cached"], json!(false));
    let t2 = ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": null})));
    assert_eq!(t2["cached"], json!(true));
    assert_eq!(t2["tools"], t["tools"]);
    let t3 = ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": true})));
    assert_eq!(t3["cached"], json!(false));

    let st = server_status(&mut c, &id);
    assert_eq!(st["connected"], json!(true));
    assert_eq!(st["tool_count"], json!(4));
    assert_eq!(st["server_name"], json!("fake-mcp"));
    let pid = st["process_id"].as_i64().expect("a stdio server has a process id");
    assert!(pid > 0);
    assert!(inst.data_dir().join("mcp").join(format!("{}.log", id)).is_file(), "stderr goes to the server log");

    // remove_server stops the process and forgets the server
    let j = ok(&mcp(&mut c, "remove_server", json!({"id": id})));
    assert_eq!(j["removed"], json!(true));
    #[cfg(unix)]
    wait_until("the stdio server stops", || !alive(pid));
    let j = ok(&mcp(&mut c, "servers", json!({})));
    assert_eq!(j["servers"], json!([]));
    let m = err(&mcp(&mut c, "connect", json!({"id": id})));
    assert!(m.contains("no MCP server"), "{}", m);
}

#[test]
fn m02_streamable_http_server() {
    let inst = start();
    let mut c = inst.login_admin();
    let fake = FakeHttp::start(&scratch(&inst, "http"), None);
    let id = add(&mut c, json!({"name": "Fake HTTP", "transport": "http", "url": fake.url}));
    let j = ok(&mcp(&mut c, "connect", json!({"id": id})));
    assert_eq!(j["server_name"], json!("fake-mcp"));
    assert_eq!(j["server_version"], json!("1.2.3"));
    assert_eq!(j["process_id"], Value::Null);
    let t = ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": false})));
    check_four_tools(&t);
    let r = ok(&call(&mut c, &id, "echo", json!({"message": "over http"}), Value::Null, Value::Null));
    assert_eq!(r["ok"], json!(true));
    assert_eq!(r["structured"], json!({"message": "over http"}));
    // the fingerprints are the same whichever transport lists them
    let fake2 = add_stdio(&mut c, &inst, json!({})).0;
    let t2 = ok(&mcp(&mut c, "tools", json!({"server": fake2, "refresh": false})));
    assert_eq!(tool(&t, "echo")["fingerprint"], tool(&t2, "echo")["fingerprint"]);
}

#[test]
fn m03_m04_m05_m08_call_results() {
    let inst = start();
    let mut c = inst.login_admin();
    let (id, _) = add_stdio(&mut c, &inst, json!({}));
    let t = ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": null})));
    let fp = tool(&t, "echo")["fingerprint"].clone();

    // M03 echo: ok, structured = the args
    let args = json!({"message": "hello", "count": 3});
    let r = ok(&call(&mut c, &id, "echo", args.clone(), fp, json!(30)));
    assert_eq!(r["ok"], json!(true));
    assert_eq!(r["structured"], args);
    assert_eq!(serde_json::from_str::<Value>(r["text"].as_str().unwrap()).unwrap(), args);
    assert_eq!(r["content"][0]["type"], json!("text"));
    assert!(r["ms"].as_i64().unwrap() >= 0);
    assert!(r.get("error").is_none());

    // args may come as JSON text (the form a web call sends)
    let r = ok(&call(&mut c, &id, "echo", json!(r#"{"message":"as text"}"#), Value::Null, Value::Null));
    assert_eq!(r["structured"], json!({"message": "as text"}));

    // M04 fail: ok false with the error text
    let r = ok(&call(&mut c, &id, "fail", json!({}), Value::Null, Value::Null));
    assert_eq!(r["ok"], json!(false));
    assert_eq!(r["error"], json!("It failed on purpose."));

    // M05 slow with timeout 1: ok false, "didn't answer within 1 s" (the
    // tool is named in detail)
    let r = ok(&call(&mut c, &id, "slow", json!({"seconds": 4}), Value::Null, json!(1)));
    assert_eq!(r["ok"], json!(false));
    assert!(r["error"].as_str().unwrap().ends_with("didn't answer within 1 s."), "{}", r);
    assert!(r["detail"].as_str().unwrap().contains("slow"), "{}", r);
    // and the server still answers afterwards
    let r = ok(&call(&mut c, &id, "echo", json!({"message": "after"}), Value::Null, Value::Null));
    assert_eq!(r["ok"], json!(true));

    // M08 image: {type, mime_type, bytes}, never the base64 data
    let (text, v) = call(&mut c, &id, "image", json!({}), Value::Null, Value::Null);
    let r = ok(&(text.clone(), v));
    assert_eq!(r["content"][0], json!({"type": "image", "mime_type": "image/png", "bytes": 16}));
    assert_eq!(r["text"], json!("a tiny image"));
    assert!(!text.contains("iVBORw0KGgo"), "base64 image data in the reply: {}", text);

    // bad timeouts are refused
    let m = err(&call(&mut c, &id, "echo", json!({"message": "x"}), Value::Null, json!(601)));
    assert!(m.contains("1 to 600"), "{}", m);
}

#[test]
fn m06_m07_refusals_happen_before_any_call() {
    let inst = start();
    let mut c = inst.login_admin();
    let (id, log) = add_stdio(&mut c, &inst, json!({}));
    ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": null})));

    // M06 a fingerprint that doesn't match
    let m = err(&call(&mut c, &id, "echo", json!({"message": "x"}), json!("0".repeat(64)), Value::Null));
    assert_eq!(m, "echo on Fake stdio changed since this automation was saved. Open the automation, check the step, and save it again.");
    // M07 a required field missing, and a wrong type
    let m = err(&call(&mut c, &id, "echo", json!({"count": 1}), Value::Null, Value::Null));
    assert!(m.contains("needs the argument message"), "{}", m);
    let m = err(&call(&mut c, &id, "echo", json!({"message": "x", "count": "one"}), Value::Null, Value::Null));
    assert!(m.contains("count") && m.contains("whole number"), "{}", m);
    let m = err(&call(&mut c, &id, "nope", json!({}), Value::Null, Value::Null));
    assert!(m.contains("no tool named nope"), "{}", m);
    // a call that does go through shows up in the server's log; the
    // refused ones never did
    ok(&call(&mut c, &id, "echo", json!({"message": "real"}), Value::Null, Value::Null));
    wait_until("the fake server logs the call", || calls_in(&log, "echo") == 1);
    assert_eq!(calls_in(&log, "nope"), 0);

    // a call with a fingerprint checks it against a fresh tools/list (a
    // server may change a tool without sending list_changed); without one
    // the cache is used
    let lists = |l: &Path| fs::read_to_string(l).unwrap_or_default().lines().filter(|x| *x == "list").count();
    let t = ok(&mcp(&mut c, "tools", json!({"server": id, "refresh": null})));
    let before = lists(&log);
    ok(&call(&mut c, &id, "echo", json!({"message": "cached"}), Value::Null, Value::Null));
    ok(&call(&mut c, &id, "echo", json!({"message": "fresh"}), tool(&t, "echo")["fingerprint"].clone(), Value::Null));
    wait_until("the fake server logs both calls", || calls_in(&log, "echo") == 3);
    assert_eq!(lists(&log), before + 1);
}

#[cfg(unix)]
#[test]
fn m09_a_killed_stdio_server_is_restarted() {
    let inst = start();
    let mut c = inst.login_admin();
    let (id, log) = add_stdio(&mut c, &inst, json!({}));
    ok(&call(&mut c, &id, "echo", json!({"message": "1"}), Value::Null, Value::Null));
    let pid = server_status(&mut c, &id)["process_id"].as_i64().unwrap();
    assert!(Command::new("kill").arg("-9").arg(pid.to_string()).status().unwrap().success());
    wait_until("the client notices the server stopped", || server_status(&mut c, &id)["connected"] == json!(false));
    let r = ok(&call(&mut c, &id, "echo", json!({"message": "2"}), Value::Null, Value::Null));
    assert_eq!(r["ok"], json!(true), "{}", r);
    let st = server_status(&mut c, &id);
    assert_eq!(st["connected"], json!(true));
    assert_ne!(st["process_id"].as_i64().unwrap(), pid);
    assert_eq!(fs::read_to_string(&log).unwrap().lines().filter(|l| *l == "init").count(), 2);
}

/// Every file of the instance outside its store and crate whose bytes contain `needle`.
fn files_containing(inst: &Instance, needle: &str) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out) } else { out.push(p) }
            }
        }
    }
    let mut all = Vec::new();
    for e in fs::read_dir(&inst.dir).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if e.path().is_dir() {
            if name == "tmp" {
                // tmp/stdio, tmp/http, tmp/bearer are the fake servers' own files
                for t in fs::read_dir(e.path()).unwrap().flatten() {
                    let tn = t.file_name().to_string_lossy().to_string();
                    if t.path().is_dir() && ["stdio", "http", "bearer"].contains(&tn.as_str()) {
                        continue;
                    }
                    if t.path().is_dir() { walk(&t.path(), &mut all) } else { all.push(t.path()) }
                }
            } else if !["data", "automations"].contains(&name.as_str()) {
                walk(&e.path(), &mut all);
            }
        } else {
            all.push(e.path());
        }
    }
    all.into_iter().filter(|p| fs::read(p).map(|b| b.windows(needle.len()).any(|w| w == needle.as_bytes())).unwrap_or(false)).collect()
}

fn set_secret(c: &mut Client, name: &str, value: &str) {
    let r = c.exec_cmd("automations", "vault", "set", &json!({"name": name, "kind": "token", "value": value, "note": "", "nn_sessionid": ""}).to_string());
    assert!(r.text().contains("\"status\":\"ok\""), "{}", r.text());
}

#[test]
fn m10_secrets_reach_the_server_and_nowhere_else() {
    let inst = start();
    let mut c = inst.login_admin();
    let token = format!("tok-{}", random_token());
    set_secret(&mut c, "fake_token", &token);
    let mut replies = String::new();

    // bearer auth over HTTP
    let fake = FakeHttp::start(&scratch(&inst, "bearer"), Some(&token));
    let id = add(&mut c, json!({"name": "Bearer HTTP", "transport": "http", "url": fake.url, "auth": {"kind": "bearer", "secret": "fake_token"}}));
    for (cmd, args) in [
        ("connect", json!({"id": id})),
        ("tools", json!({"server": id, "refresh": true})),
        ("call", json!({"server": id, "tool": "echo", "args": {"message": "x"}, "fingerprint": null, "timeout_secs": null})),
        ("servers", json!({})),
    ] {
        let r = mcp(&mut c, cmd, args);
        ok(&r);
        replies.push_str(&r.0);
    }
    let seen = fs::read_to_string(&fake.log).unwrap();
    assert!(seen.lines().any(|l| l == "auth ok"), "the server never saw the token");
    assert!(!seen.lines().any(|l| l == "auth bad"), "the server saw a wrong token");

    // without auth the same server says 401, and the reply says so plainly
    // (the status itself is in detail)
    let open = add(&mut c, json!({"name": "No auth", "transport": "http", "url": fake.url}));
    let r = mcp(&mut c, "connect", json!({"id": open}));
    assert_eq!(err(&r), "No auth refused the credentials.");
    assert!(r.1["detail"].as_str().unwrap_or("").contains("Auth required"), "{}", r.0);

    // a stdio server gets the secret as an environment variable; its stderr
    // (which prints it) is redacted in the server log
    let (sid, slog) = add_stdio(&mut c, &inst, json!({"FAKE_MCP_SECRET": "fake_token"}));
    let r = mcp(&mut c, "connect", json!({"id": sid}));
    ok(&r);
    replies.push_str(&r.0);
    wait_until("the fake server logs its environment", || fs::read_to_string(&slog).unwrap_or_default().contains("env FAKE_MCP_SECRET"));
    assert!(fs::read_to_string(&slog).unwrap().contains(&format!("env FAKE_MCP_SECRET len={}", token.len())));
    let mlog = inst.data_dir().join("mcp").join(format!("{}.log", sid));
    wait_until("stderr reaches the server log", || fs::read_to_string(&mlog).unwrap_or_default().contains("debug: starting"));
    assert!(fs::read_to_string(&mlog).unwrap().contains("token=••••(fake_token)"));

    assert!(!replies.contains(&token), "a reply holds the token");
    let leaks = files_containing(&inst, &token);
    assert!(leaks.is_empty(), "the token is in {:?}", leaks);

    // the vault knows who uses the secret
    let r = c.exec_cmd("automations", "vault", "used_by", r#"{"name":"fake_token"}"#);
    let u: Value = serde_json::from_str(&r.text()).unwrap();
    let fields: Vec<&str> = u["used_by"].as_array().unwrap().iter().map(|x| x["field"].as_str().unwrap_or("")).collect();
    assert!(fields.contains(&"auth.secret") && fields.contains(&"env.FAKE_MCP_SECRET"), "{}", u);
}

#[test]
fn m11_bad_definitions_are_refused() {
    let inst = start();
    let mut c = inst.login_admin();
    let refuse = |c: &mut Client, server: Value, want: &str| {
        let m = err(&mcp(c, "add_server", json!({"server": server, "nn_sessionid": ""})));
        assert!(m.contains(want), "{} -> {}", server, m);
    };
    refuse(&mut c, json!({"name": "F", "transport": "http", "url": "file:///etc/passwd"}), "http:// or https://");
    refuse(&mut c, json!({"name": "F", "transport": "http", "url": "ftp://example.com/"}), "http:// or https://");
    refuse(&mut c, json!({"name": "F", "transport": "http", "url": "https://user:pw@example.com/mcp"}), "Don't put a user name");
    refuse(&mut c, json!({"name": "S", "transport": "stdio", "command": "no-such-program-automations-test"}), "isn't on this computer's PATH");
    refuse(&mut c, json!({"name": "S", "transport": "stdio", "command": "./relative/server"}), "isn't on this computer's PATH");
    refuse(&mut c, json!({"name": "S", "transport": "sse", "url": "https://example.com"}), "transport must be http or stdio");
    refuse(&mut c, json!({"name": "", "transport": "http", "url": "https://example.com"}), "name");
    refuse(&mut c, json!({"name": "G", "transport": "http", "url": "https://example.com", "auth": {"kind": "bearer", "secret": "missing"}}), "isn't in the vault");
    refuse(&mut c, json!({"name": "G", "transport": "stdio", "command": fake_bin().to_string_lossy(), "env": {"TOKEN": "missing"}}), "isn't in the vault");
    refuse(&mut c, json!({"name": "G", "transport": "stdio", "command": fake_bin().to_string_lossy(), "env": {"BAD-NAME": "x"}}), "environment variable name");
    let m = err(&mcp(&mut c, "add_server", json!({"server": "not json", "nn_sessionid": ""})));
    assert!(m.contains("JSON"), "{}", m);
    let j = ok(&mcp(&mut c, "servers", json!({})));
    assert_eq!(j["servers"], json!([]));

    // a turned-off server isn't connected
    let id = add(&mut c, json!({"name": "Off", "transport": "stdio", "command": fake_bin().to_string_lossy(), "args": ["stdio"], "enabled": false}));
    let m = err(&mcp(&mut c, "connect", json!({"id": id})));
    assert!(m.contains("turned off"), "{}", m);
    assert_eq!(server_status(&mut c, &id)["state"], json!("off"));
}

#[test]
fn m13_only_admins() {
    let inst = start();
    let mut admin = inst.login_admin();
    let (id, log) = add_stdio(&mut admin, &inst, json!({}));
    let calls = [
        ("servers", json!({})),
        ("add_server", json!({"server": {"name": "X", "transport": "http", "url": "https://example.com"}, "nn_sessionid": ""})),
        ("remove_server", json!({"id": id})),
        ("connect", json!({"id": id})),
        ("tools", json!({"server": id, "refresh": null})),
        ("call", json!({"server": id, "tool": "echo", "args": {"message": "x"}, "fingerprint": null, "timeout_secs": null})),
        ("test_mcp", json!({})),
        ("oauth_start", json!({"server": id, "origin": null, "nn_sessionid": ""})),
    ];
    for who in ["user", "anonymous"] {
        let mut c = if who == "user" { inst.login_user() } else { inst.client() };
        for (cmd, args) in calls.iter() {
            let r = c.exec_cmd("automations", "mcp", cmd, &args.to_string());
            let t = r.text();
            assert!(t.contains("UNAUTHORIZED") || r.status == 401 || r.status == 403, "{} ran {}: {}", who, cmd, t);
            assert!(!t.contains("\"status\":\"ok\""), "{} ran {}: {}", who, cmd, t);
        }
    }
    assert_eq!(calls_in(&log, "echo"), 0);
    let j = ok(&mcp(&mut admin, "servers", json!({})));
    assert_eq!(j["servers"].as_array().unwrap().len(), 1);
    let j = ok(&mcp(&mut admin, "test_mcp", json!({})));
    assert_eq!(j["all_ok"], json!(true), "{}", j);
}

// ---- M12: OAuth sign-in against the fake authorization server ----

/// A plain GET to another server (the fake sign-in service), no redirects:
/// (status, Location).
fn http_get(url: &str) -> (u16, String) {
    use std::io::{Read, Write};
    let rest = url.strip_prefix("http://").expect("an http URL");
    let (hostport, path) = rest.split_once('/').map(|(h, p)| (h, format!("/{}", p))).unwrap_or((rest, "/".to_string()));
    let mut s = std::net::TcpStream::connect(hostport).unwrap();
    write!(s, "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n", path, hostport).unwrap();
    let mut buf = String::new();
    s.read_to_string(&mut buf).unwrap();
    let status = buf.split_whitespace().nth(1).unwrap().parse().unwrap();
    let loc = buf.lines().find_map(|l| l.strip_prefix("Location: ")).unwrap_or("").trim().to_string();
    (status, loc)
}

fn http_post(url: &str) -> u16 {
    use std::io::{Read, Write};
    let rest = url.strip_prefix("http://").unwrap();
    let (hostport, path) = rest.split_once('/').map(|(h, p)| (h, format!("/{}", p))).unwrap();
    let mut s = std::net::TcpStream::connect(hostport).unwrap();
    write!(s, "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", path, hostport).unwrap();
    let mut buf = String::new();
    s.read_to_string(&mut buf).unwrap();
    buf.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn log_count(log: &Path, line: &str) -> usize {
    fs::read_to_string(log).unwrap_or_default().lines().filter(|l| *l == line).count()
}

fn vault_names(c: &mut Client) -> Vec<(String, String)> {
    let r = c.exec_cmd("automations", "vault", "list", "{}");
    let v: Value = serde_json::from_str(&r.text()).unwrap();
    v["entries"].as_array().unwrap().iter().map(|e| (e["name"].as_str().unwrap().to_string(), e["kind"].as_str().unwrap().to_string())).collect()
}

/// The instance-relative path of a callback URL.
fn local(inst: &Instance, url: &str) -> String {
    url.strip_prefix(&inst.base_url()).unwrap_or_else(|| panic!("{} isn't on this instance", url)).to_string()
}

#[test]
fn m12_oauth_sign_in_stores_tokens_and_refreshes() {
    let inst = start();
    let mut c = inst.login_admin();
    // tokens live 32 s; the client renews them 30 s before expiry
    let fake = FakeHttp::start_with(&scratch(&inst, "oauth"), &["--oauth", "--expires", "32"]);
    let fake_pid = fake.child.id();
    let id = add(&mut c, json!({"name": "Fake OAuth", "transport": "http", "url": fake.url, "auth": {"kind": "oauth"}}));
    let st = server_status(&mut c, &id);
    assert_eq!((st["signed_in"].clone(), st["needs_sign_in"].clone()), (json!(false), json!(true)));
    let m = err(&mcp(&mut c, "connect", json!({"id": id})));
    assert!(m.contains("isn't signed in yet"), "{}", m);

    let j = ok(&mcp(&mut c, "oauth_start", json!({"server": id, "origin": inst.base_url(), "nn_sessionid": ""})));
    let redirect = format!("{}/automations/mcp_oauth_callback", inst.base_url());
    assert_eq!(j["redirect_uri"], json!(redirect));
    assert_eq!(j["expires_in"], json!(600));
    let url = j["url"].as_str().unwrap().to_string();
    assert!(url.contains("code_challenge_method=S256") && url.contains("code_challenge=") && url.contains("state="), "{}", url);

    // the "browser" goes to the sign-in service, which sends it back
    let (status, loc) = http_get(&url);
    assert_eq!(status, 302);
    assert!(loc.starts_with(&redirect) && loc.contains("code=") && loc.contains("state="), "{}", loc);
    assert_eq!(log_count(&fake.log, "register"), 1, "dynamic client registration");
    assert_eq!(log_count(&fake.log, "authorize S256"), 1);

    // a wrong state does nothing and says so
    let r = c.get("/automations/mcp_oauth_callback?code=abc&state=not-the-state");
    assert_eq!(r.status, 400);
    assert!(r.text().contains("expired or was already used"), "{}", r.text());
    // the right state from another browser session does nothing either
    let r = inst.client().get(&local(&inst, &loc));
    assert_eq!(r.status, 400);
    assert!(r.text().contains("another browser session"), "{}", r.text());
    assert!(vault_names(&mut c).is_empty());
    assert_eq!(log_count(&fake.log, "token"), 0);

    // the admin's own browser session finishes it
    let r = c.get(&local(&inst, &loc));
    assert_eq!(r.status, 200, "{}", r.text());
    assert!(r.header("content-type").unwrap_or("").starts_with("text/html"));
    assert!(r.header("content-security-policy").unwrap_or("").contains("default-src 'none'"));
    let page = r.text();
    assert!(page.contains("Signed in to Fake OAuth. You can close this tab."), "{}", page);
    assert!(!page.to_lowercase().contains("<script"));
    assert_eq!(log_count(&fake.log, "token"), 1, "code exchanged once, with the PKCE verifier");
    assert_eq!(log_count(&fake.log, "pkce bad"), 0);
    let (a, rname) = (format!("mcp_{}_access", id), format!("mcp_{}_refresh", id));
    let names = vault_names(&mut c);
    assert!(names.contains(&(a.clone(), "oauth".to_string())) && names.contains(&(rname.clone(), "oauth".to_string())), "{:?}", names);
    // the same link works once
    let r = c.get(&local(&inst, &loc));
    assert!(r.text().contains("expired or was already used"));

    let st = server_status(&mut c, &id);
    assert_eq!((st["signed_in"].clone(), st["needs_sign_in"].clone()), (json!(true), json!(false)));
    let r = ok(&call(&mut c, &id, "echo", json!({"message": "signed in"}), Value::Null, Value::Null));
    assert_eq!(r["ok"], json!(true));

    // 3 s later the token has under 30 s left: the next request renews it
    std::thread::sleep(Duration::from_secs(3));
    let r = ok(&call(&mut c, &id, "echo", json!({"message": "renewed"}), Value::Null, Value::Null));
    assert_eq!(r["ok"], json!(true));
    assert!(log_count(&fake.log, "refresh") >= 1, "the token was never refreshed");
    assert_eq!(log_count(&fake.log, "refresh bad"), 0);

    // tokens are only in the vault, encrypted
    for prefix in [format!("at-{}-", fake_pid), format!("rt-{}-", fake_pid)] {
        let leaks = files_containing(&inst, &prefix);
        assert!(leaks.is_empty(), "a token is in {:?}", leaks);
    }

    // the provider forgets every token: the server says Sign in again
    assert_eq!(http_post(&fake.url.replace("/mcp", "/fake/revoke")), 200);
    let m = err(&call(&mut c, &id, "echo", json!({"message": "after revoke"}), Value::Null, Value::Null));
    assert!(m.starts_with("Sign in again:"), "{}", m);
    let st = server_status(&mut c, &id);
    assert_eq!(st["needs_sign_in"], json!(true), "{}", st);
    assert!(st["last_error"].as_str().unwrap().starts_with("Sign in again:"));

    // the vault refuses to delete the tokens while the server uses them;
    // removing the server removes them
    let r = c.exec_cmd("automations", "vault", "delete", &json!({"name": a, "force": false}).to_string());
    assert!(r.text().contains("Fake OAuth"), "{}", r.text());
    ok(&mcp(&mut c, "remove_server", json!({"id": id})));
    assert!(vault_names(&mut c).is_empty());
}

#[test]
fn m12_an_expired_state_does_nothing() {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    let inst = Instance::start_with_config(&[("automations_oauth_state_secs", "1")]);
    let mut c = inst.login_admin();
    let fake = FakeHttp::start_with(&scratch(&inst, "oauth"), &["--oauth"]);
    let id = add(&mut c, json!({"name": "Fake OAuth", "transport": "http", "url": fake.url, "auth": {"kind": "oauth"}}));
    let j = ok(&mcp(&mut c, "oauth_start", json!({"server": id, "origin": inst.base_url(), "nn_sessionid": ""})));
    assert_eq!(j["expires_in"], json!(1));
    let (_, loc) = http_get(j["url"].as_str().unwrap());
    std::thread::sleep(Duration::from_millis(1500));
    let r = c.get(&local(&inst, &loc));
    assert_eq!(r.status, 400);
    assert!(r.text().contains("expired or was already used"), "{}", r.text());
    assert!(vault_names(&mut c).is_empty());
    assert_eq!(log_count(&fake.log, "token"), 0, "no code was exchanged");
    // a provider error is shown as a sentence, and nothing is stored
    let j = ok(&mcp(&mut c, "oauth_start", json!({"server": id, "origin": inst.base_url(), "nn_sessionid": ""})));
    let state = j["url"].as_str().unwrap().split("state=").nth(1).unwrap().split('&').next().unwrap().to_string();
    let r = c.get(&format!("/automations/mcp_oauth_callback?error=access_denied&state={}", state));
    assert!(r.text().contains("cancelled or refused") && r.text().contains("access_denied"), "{}", r.text());
    assert!(vault_names(&mut c).is_empty());
    // oauth_start refuses a server without oauth, and a bad origin
    let plain = add(&mut c, json!({"name": "Plain", "transport": "http", "url": fake.url}));
    assert!(err(&mcp(&mut c, "oauth_start", json!({"server": plain, "origin": inst.base_url(), "nn_sessionid": ""}))).contains("doesn't use OAuth"));
    assert!(err(&mcp(&mut c, "oauth_start", json!({"server": id, "origin": "javascript:alert(1)", "nn_sessionid": ""}))).contains("origin"));
}
