//! QA security sweep (6-QA Phase 3), local fakes only.
//!
//! S1 every command of the library, enumerated from the store: only
//!    `webhook` and `mcp_oauth_callback` are anonymous; every other one is
//!    refused to an anonymous visitor and to a signed-in non-admin, on every
//!    route (/automations/<cmd>, /app/exec, the WebSocket), and nothing
//!    changes on disk.
//! S2 path inputs (ids, step ids, run ids, secret names, server ids) with
//!    `..`, `/`, `\`, NUL, absolute paths, very long values: refused, and
//!    nothing is written outside runtime/automations.
//! S3 a secret used every way a step can use it (script env, stdout,
//!    stderr, base64 of it, HTTP header/query/body, MCP args, a `when`, a
//!    failing step's error, an on_failure chain, a webhook run) appears in
//!    no file of the instance, no API answer and no event, in plain, base64
//!    or URL-encoded form; and no repo history ever held instance state.
//! S5 the webhook's 404s are identical, and a wrong token on a real id is
//!    not usefully slower or faster than an unknown id.
//! S6 vault files are mode 600 and runtime/automations 700 (Unix).
//! S8 data from outside (a webhook's body, query and headers, an event's
//!    data) that looks like a template is inserted as text: it can't name a
//!    secret or another step's output.
//!
//! S4 (innerHTML) waits for the UI (session 4); S7 is a README check in
//! the QA report.

mod common;
#[path = "qa_support/mod.rs"]
mod qa;

use common::*;
use qa::*;
use serde_json::json;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// Every (control, command) of the library, from the store.
fn all_commands() -> Vec<(String, String, Vec<String>)> {
    let mut out = Vec::new();
    let controls = store_record(LIB, "controls").get_object("data").get_array("list");
    for c in controls.objects() {
        let c = c.object();
        let ctl = c.get_string("name");
        for x in store_record(LIB, &c.get_string("id")).get_object("data").get_array("cmd").objects() {
            let x = x.object();
            let rec = store_record(LIB, &x.get_string("id"));
            let readers: Vec<String> = rec.get_array("readers").objects().iter().map(|r| r.string()).collect();
            out.push((ctl.clone(), x.get_string("name"), readers));
        }
    }
    out
}

/// Paths (relative) of every file under `dir` except those under `skip`.
fn paths_outside(dir: &Path, skip: &Path) -> BTreeSet<PathBuf> {
    all_files(dir)
        .into_iter()
        .filter(|p| !p.starts_with(skip))
        .map(|p| p.strip_prefix(dir).unwrap().to_path_buf())
        .collect()
}

fn denied(r: &Response) -> bool {
    let t = r.text();
    (t.contains("UNAUTHORIZED") || r.status == 401 || r.status == 403) && !t.contains("\"status\":\"ok\"")
}

// ---------------------------------------------------------------- S1

#[test]
fn s1_only_the_two_entry_points_are_anonymous_and_every_other_command_is_admin_only() {
    let inst = start();
    let mut admin = inst.login_admin();
    // Something to reach: an automation, a run, a secret.
    let aid = save(&mut admin, &json!({"name": "S1", "steps": [{"id": "s1", "kind": "command",
        "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let rid = run_now(&mut admin, &aid, "");
    wait(&mut admin, &rid);
    vault_set(&mut admin, "s1_secret", &secret_value());

    let cmds = all_commands();
    let anon_cmds: Vec<String> = cmds.iter().filter(|c| c.2.iter().any(|r| r == "anonymous")).map(|c| format!("{}.{}", c.0, c.1)).collect();
    assert_eq!(anon_cmds, vec!["automations.webhook".to_string(), "automations.mcp_oauth_callback".to_string()],
        "anonymous commands in the store");
    // Every other command has empty readers (admin-only).
    for (ctl, cmd, readers) in &cmds {
        if !anon_cmds.contains(&format!("{}.{}", ctl, cmd)) {
            assert!(readers.is_empty(), "{}.{} readers {:?}", ctl, cmd, readers);
        }
    }

    let before = paths_outside(&inst.dir, &inst.dir.join("users")); // sessions may change under users/
    let data_before = all_files(&inst.data_dir());
    let args = json!({"id": aid, "run": rid, "automation": aid, "name": "s1_secret", "server": "x", "step": "s1",
        "run_id": rid, "step_id": "s1", "value": 1, "data": {}, "enabled": false, "delete_runs": true, "force": true,
        "shell": "sh", "script": "touch pwned", "method": "GET", "url": "http://127.0.0.1:9/", "kind": "token",
        "app": "automations_test", "event": "ping", "at": 1, "keep_runs": 1, "nn_sessionid": ""}).to_string();
    let mut checked = 0;
    for who in ["tester", "anonymous"] {
        for (ctl, cmd, _) in &cmds {
            if anon_cmds.contains(&format!("{}.{}", ctl, cmd)) {
                continue;
            }
            let mut c = if who == "tester" { inst.login_user() } else { inst.client() };
            let r = c.exec_cmd(LIB, ctl, cmd, &args);
            assert!(denied(&r), "{} ran {}.{} through app.exec: {}", who, ctl, cmd, r.text());
            if ctl == "automations" {
                let r = c.post_form(&format!("/automations/{}", cmd), &[("id", &aid), ("automation", "{}"), ("enabled", "false")]);
                assert!(denied(&r), "{} ran /automations/{}: {}", who, cmd, r.text());
                let r = c.get(&format!("/automations/{}?id={}", cmd, aid));
                assert!(denied(&r), "{} ran GET /automations/{}: {}", who, cmd, r.text());
                let mut ws = c.websocket();
                let o = ws.command("automations", cmd, &format!(r#"{{"id":"{}"}}"#, aid), 7);
                assert!(o.to_string().contains("UNAUTHORIZED") && !o.to_string().contains("\"status\":\"ok\""),
                    "{} ran {} over the WebSocket: {}", who, cmd, o.to_string());
            }
            checked += 1;
        }
    }
    assert!(checked >= 2 * 60, "checked {}", checked);

    // The two anonymous entry points answer anonymously, and only with
    // their own refusals.
    let mut anon = inst.client();
    let r = anon.request("POST", &format!("/automations/webhook?id={}", aid), &[("X-Automations-Token", "x")], Some(b"{}"));
    assert_eq!((r.status, r.text().trim().to_string()), (404, r#"{"status":"err","msg":"Not found"}"#.to_string()));
    let r = anon.get("/automations/mcp_oauth_callback?code=x&state=nosuchstate");
    assert!(!r.text().contains("UNAUTHORIZED") && !r.text().contains("\"status\":\"ok\""), "{}", r.text());

    // Nothing changed: the automation, its run, the secret, no new files.
    assert_eq!(all_files(&inst.data_dir()), data_before);
    assert_eq!(paths_outside(&inst.dir, &inst.dir.join("users")), before);
    assert!(list_row(&mut admin, &aid).get_boolean("enabled"));
    assert!(!inst.dir.join("pwned").exists() && all_files(&inst.dir).iter().all(|p| !p.ends_with("pwned")));
}

// ---------------------------------------------------------------- S2

const BAD_PLAIN: [&str; 6] = ["..", "../x", "a/b", "a\\b", "a\u{0}b", "."];

/// Bad path parts; `canary` makes any file they managed to create findable.
fn bad_values(canary: &str) -> Vec<String> {
    let mut v: Vec<String> = BAD_PLAIN.iter().map(|s| s.to_string()).collect();
    v.push(format!("../../{}", canary));
    v.push(format!("..\\..\\{}", canary));
    v.push(format!("{}/{}", std::env::temp_dir().display(), canary));
    v.push(format!("{}%2F..%2F{}", canary, canary));
    v.push(format!("{} ", canary));
    v.push("x".repeat(5000));
    v
}

#[test]
fn s2_path_inputs_are_refused_and_nothing_lands_outside_the_data_folder() {
    let inst = start();
    let mut admin = inst.login_admin();
    let aid = save(&mut admin, &json!({"name": "S2", "steps": [{"id": "s1", "kind": "command",
        "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let rid = run_now(&mut admin, &aid, "");
    wait(&mut admin, &rid);
    vault_set(&mut admin, "s2_secret", &secret_value());

    let canary = format!("qa-escape-{}", &random_token()[..12]);
    let before = paths_outside(&inst.dir, &inst.data_dir());
    let mut accepted = Vec::new();
    let mut check = |what: String, r: Response| {
        let t = r.text();
        let refused = t.contains("\"status\":\"err\"") || r.status == 404;
        if !refused {
            accepted.push(format!("{} -> HTTP {} {}", what, r.status, &t[..t.len().min(200)]));
        }
    };
    for bad in bad_values(&canary) {
        let b = bad.as_str();
        let short = format!("{:?}", &b[..b.len().min(40)]);
        // automations.*
        for cmd in ["get", "set_enabled", "duplicate", "delete", "run", "run_now", "test_run"] {
            check(format!("automations.{} id={}", cmd, short),
                admin.call("automations", cmd, &[("id", b), ("enabled", "false"), ("delete_runs", "true"), ("data", ""), ("sample", ""), ("example", ""), ("until", ""), ("watching", "")]));
        }
        let steps = json!([{"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]);
        check(format!("save automation.id={}", short), admin.call("automations", "save", &[
            ("automation", &json!({"id": b, "name": "x", "steps": steps}).to_string()), ("regenerate_token", "false")]));
        check(format!("save step id={}", short), admin.call("automations", "save", &[
            ("automation", &json!({"name": "x", "steps": [{"id": b, "kind": "command",
                "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}).to_string()),
            ("regenerate_token", "false")]));
        check(format!("save on_failure={}", short), admin.call("automations", "save", &[
            ("automation", &json!({"name": "x", "on_failure": b, "steps": steps}).to_string()), ("regenerate_token", "false")]));
        // runs.*
        for cmd in ["get", "retry", "delete"] {
            check(format!("runs.{} run={}", cmd, short), admin.exec_cmd(LIB, "runs", cmd, &json!({"run": b, "nn_sessionid": ""}).to_string()));
        }
        check(format!("runs.log run={}", short), admin.exec_cmd(LIB, "runs", "log",
            &json!({"run": b, "step": "s1", "offset": null, "limit": null}).to_string()));
        check(format!("runs.log step={}", short), admin.exec_cmd(LIB, "runs", "log",
            &json!({"run": rid, "step": b, "offset": null, "limit": null}).to_string()));
        if !b.is_empty() {
            check(format!("runs.list automation={}", short), admin.exec_cmd(LIB, "runs", "list",
                &json!({"automation": b, "status": null, "limit": null, "before": null}).to_string()));
            check(format!("runs.prune automation={}", short), admin.exec_cmd(LIB, "runs", "prune", &json!({"automation": b}).to_string()));
        }
        // engine.*
        check(format!("engine.cancel run={}", short), admin.exec_cmd(LIB, "engine", "cancel", &json!({"run": b}).to_string()));
        for cmd in ["arm", "disarm"] {
            check(format!("engine.{} automation={}", cmd, short), admin.exec_cmd(LIB, "engine", cmd, &json!({"automation": b}).to_string()));
        }
        check(format!("engine.run automation={}", short), admin.exec_cmd(LIB, "engine", "run",
            &json!({"automation": b, "trigger_kind": "manual", "trigger_data": {}, "by": "admin", "nn_sessionid": ""}).to_string()));
        // The timer callback: a timer it doesn't know (looked up in memory,
        // never on disk) is a no-op by design, answered with an empty ok.
        let r = admin.exec_cmd(LIB, "engine", "on_timer", &json!({"automation": b, "at": 1}).to_string());
        let j = json_of(&r);
        assert!(j["status"] == json!("err") || (j["status"] == json!("ok") && j["data"] == json!({})),
            "engine.on_timer automation={}: {}", short, r.text());
        // vault.*
        check(format!("vault.set name={}", short), admin.exec_cmd(LIB, "vault", "set",
            &json!({"name": b, "kind": "token", "value": "abcdefgh", "note": "", "nn_sessionid": ""}).to_string()));
        for cmd in ["delete", "used_by"] {
            check(format!("vault.{} name={}", cmd, short), admin.exec_cmd(LIB, "vault", cmd, &json!({"name": b, "force": true}).to_string()));
        }
        // mcp.*
        check(format!("mcp.add_server id={}", short), admin.exec_cmd(LIB, "mcp", "add_server",
            &json!({"server": {"id": b, "name": "x", "transport": "http", "url": "http://127.0.0.1:9/mcp"}, "nn_sessionid": ""}).to_string()));
        for cmd in ["remove_server", "connect"] {
            check(format!("mcp.{} id={}", cmd, short), admin.exec_cmd(LIB, "mcp", cmd, &json!({"id": b}).to_string()));
        }
        check(format!("mcp.tools server={}", short), admin.exec_cmd(LIB, "mcp", "tools", &json!({"server": b, "refresh": true}).to_string()));
        check(format!("mcp.call server={}", short), admin.exec_cmd(LIB, "mcp", "call",
            &json!({"server": b, "tool": "echo", "args": {}, "fingerprint": null, "timeout_secs": null}).to_string()));
        check(format!("mcp.oauth_start server={}", short), admin.exec_cmd(LIB, "mcp", "oauth_start",
            &json!({"server": b, "origin": "http://127.0.0.1", "nn_sessionid": ""}).to_string()));
        // scripts.*: the ids name the .log file.
        for key in ["run_id", "step_id", "automation_id"] {
            let mut a = json!({"shell": "sh", "script": "echo hi", "argv": null, "cwd": null, "env": null, "stdin": null,
                "timeout_secs": 10, "run_id": "r1", "step_id": "s1", "automation_id": aid, "redact": null});
            a[key] = json!(b);
            check(format!("scripts.run {}={}", key, short), admin.exec_cmd(LIB, "scripts", "run", &a.to_string()));
        }
        check(format!("scripts.cancel run_id={}", short), admin.exec_cmd(LIB, "scripts", "cancel", &json!({"run_id": b, "step_id": null}).to_string()));
        // webhook (anonymous)
        let mut anon = inst.client();
        check(format!("webhook id={}", short), anon.request("POST", &format!("/automations/webhook?id={}", encode(b)),
            &[("X-Automations-Token", "x")], Some(b"{}")));
    }
    // Nothing escaped: no new file outside runtime/automations, and no file
    // named after the canary anywhere near the instance.
    let after = paths_outside(&inst.dir, &inst.data_dir());
    let new: Vec<_> = after.difference(&before).collect();
    assert!(new.is_empty(), "new files outside runtime/automations: {:?}", new);
    let parent = inst.dir.parent().unwrap();
    let mut escaped: Vec<PathBuf> = all_files(&inst.dir).into_iter().filter(|p| p.to_string_lossy().contains(&canary)).collect();
    if let Ok(rd) = fs::read_dir(parent) {
        escaped.extend(rd.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().contains(&canary)));
    }
    assert!(escaped.is_empty(), "files named after the canary: {:?}", escaped);
    assert!(accepted.is_empty(), "accepted instead of refused:\n{}", accepted.join("\n"));
}

// ---------------------------------------------------------------- S3

#[test]
fn s3_a_secret_used_every_way_appears_nowhere() {
    let inst = start();
    let mut admin = inst.login_admin();
    let value = secret_value();
    vault_set(&mut admin, "s3", &value);
    let chat = FakeChat::start();
    let mut ws = admin.websocket();
    for ev in ["run", "step_output"] {
        ws.send_text(&format!(r#"sub {{"app":"automations","event":"{}"}}"#, ev));
    }
    std::thread::sleep(Duration::from_millis(300));

    let added = json_of(&admin.exec_cmd(LIB, "mcp", "add_server", &json!({"server": {"name": "Fake", "transport": "stdio",
        "command": fake_mcp_bin().to_string_lossy(), "args": ["stdio"]}, "nn_sessionid": ""}).to_string()));
    assert_eq!(added["status"], json!("ok"), "{}", added);
    let server = added["id"].as_str().unwrap().to_string();

    // Uses it everywhere and succeeds.
    let good = save(&mut admin, &json!({"name": "Uses s3", "steps": [
        {"id": "s1", "kind": "script", "when": "{{secret:s3}}", "params": {"shell": "sh",
            "script": "echo \"out=$T\"\necho \"err=$T\" >&2\nprintf %s \"$T\" | base64",
            "env": {"T": "{{secret:s3}}"}}},
        // argv only goes with shell none (a shell with argv is refused at save).
        {"id": "s1b", "kind": "script", "params": {"shell": "none", "argv": ["printf", "arg=%s\\n", "{{secret:s3}}"]}},
        {"id": "s2", "kind": "http", "params": {"method": "POST",
            "url": format!("http://127.0.0.1:{}/hook", chat.port),
            "query": {"k": "{{secret:s3}}"}, "headers": {"X-Key": "{{secret:s3}}"},
            "json": {"key": "{{secret:s3}}", "out": "{{steps.s1.output.stdout}}"}}},
        {"id": "s3", "kind": "mcp", "params": {"server": server, "tool": "echo", "args": {"message": "{{secret:s3}}"}}},
        {"id": "s4", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
            "params": {"value": "{{steps.s3.output.structured.message}} {{secret:s3}}"}}}]}));
    let rid = run_now(&mut admin, &good, "");
    let run = wait(&mut admin, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    let got = chat.requests();
    assert_eq!(got.len(), 1);
    assert!(got[0].0.to_lowercase().contains(&format!("x-key: {}", value.to_lowercase())), "the header reached the service");

    // Fails while using it, with an on_failure chain carrying the error.
    let catcher = save(&mut admin, &json!({"name": "Catcher", "steps": [{"id": "s1", "kind": "command",
        "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "{{trigger.data.error}}"}}}]}));
    let bad = save(&mut admin, &json!({"name": "Fails with s3", "on_failure": catcher, "steps": [
        {"id": "s1", "kind": "script", "continue_on_error": true, "params": {"shell": "sh",
            "script": "echo \"dying with $T\" >&2\nexit 3", "env": {"T": "{{secret:s3}}"}}},
        {"id": "s2", "kind": "http", "continue_on_error": true, "params": {"method": "GET",
            "url": "http://127.0.0.1:9/{{secret:s3}}?k={{secret:s3}}", "timeout_secs": 5}},
        {"id": "s3", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "fail",
            "params": {"msg": "failed on {{secret:s3}}"}}}]}));
    let rid2 = run_now(&mut admin, &bad, "");
    let run2 = wait(&mut admin, &rid2);
    assert_eq!(run2.get_string("status"), "failed", "{}", run2.to_string());
    let caught = wait_runs(&mut admin, &catcher, 1);
    let caught = wait(&mut admin, &caught[0].get_string("id"));

    // A webhook run that uses it.
    let hook = save_full(&mut admin, &json!({"name": "Hook s3", "trigger": {"kind": "webhook"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
            "params": {"value": "{{trigger.body.x}} {{secret:s3}}"}}}]}));
    let (hid, token) = (hook.get_object("data").get_string("id"), hook.get_string("token"));
    let r = inst.client().request("POST", &format!("/automations/webhook?id={}", hid),
        &[("Content-Type", "application/json"), ("X-Automations-Token", &token)], Some(br#"{"x":1}"#));
    assert_eq!(r.status, 202, "{}", r.text());
    let hrun = wait(&mut admin, &r.json().get_string("run"));
    assert_eq!(hrun.get_string("status"), "ok");

    // Every answer an admin can read.
    let mut answers = vec![run.to_string(), run2.to_string(), caught.to_string(), hrun.to_string()];
    for (ctl, cmd, args) in [
        ("runs", "list", json!({"automation": null, "status": null, "limit": 500, "before": null})),
        ("vault", "list", json!({})), ("vault", "used_by", json!({"name": "s3"})), ("mcp", "servers", json!({})),
        ("runs", "log", json!({"run": rid, "step": "s1", "offset": null, "limit": null})),
        ("runs", "log", json!({"run": rid2, "step": "s1", "offset": null, "limit": null})),
    ] {
        answers.push(admin.exec_cmd(LIB, ctl, cmd, &args.to_string()).text());
    }
    answers.push(admin.get("/automations/list").text());
    for id in [&good, &bad, &catcher, &hid] {
        answers.push(admin.call("automations", "get", &[("id", id)]).text());
    }
    for a in &answers {
        assert!(forms_in(a, &value).is_empty(), "an answer holds the secret ({:?}): {}", forms_in(a, &value), a);
    }
    // The masks are there (proves the value went through the steps).
    let all = answers.join("\n");
    assert!(all.contains("••••(s3)"), "named masks in the run records");

    // Events.
    let mut events = Vec::new();
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end && events.len() < 400 {
        let t = ws.recv_text();
        let last = t.contains(&hrun.get_string("id")) && t.contains("\"status\":\"ok\"") && t.contains("\"step\":null");
        events.push(t);
        if last {
            break;
        }
    }
    assert!(events.len() > 5, "events: {:?}", events);
    for e in &events {
        assert!(forms_in(e, &value).is_empty(), "an event holds the secret: {}", e);
    }

    // Every file of the instance: runtime, logs, store, newbound.log; the
    // vault holds only ciphertext.
    drop(ws);
    let l = leaks(&inst.dir, &value);
    assert!(l.is_empty(), "files holding the secret: {:?}", l);
    assert!(inst.data_dir().join("vault.json").is_file());
}

/// Repos to check besides this one: `AUTOMATIONS_QA_REPOS`, paths joined
/// with the OS path separator (e.g. the newbound-agent checkout).
fn repos() -> Vec<PathBuf> {
    let mut v = vec![repo_root()];
    if let Some(extra) = std::env::var_os("AUTOMATIONS_QA_REPOS") {
        v.extend(std::env::split_paths(&extra).filter(|p| !p.as_os_str().is_empty()));
    }
    v
}

#[test]
fn s3_repo_history_never_held_instance_state() {
    // Files only an instance makes; none may ever have been committed.
    let forbidden = |p: &str| {
        let name = p.rsplit('/').next().unwrap_or(p);
        name == "vault.json" || name == "vault.key" || name == "accounts.properties" || name == "newbound.log"
            || name == "server.log" || name == "botd.properties"
            || p.contains("runtime/automations/") || p.starts_with("users/") || p.contains("/users/")
            || (p.contains("/runs/") && p.ends_with(".log"))
    };
    for repo in repos() {
        let out = Command::new("git").arg("-C").arg(&repo)
            .args(["log", "--all", "--name-only", "--format="]).output();
        let out = match out {
            Ok(o) if o.status.success() => o,
            _ => {
                eprintln!("skipped {}: not a git checkout here", repo.display());
                continue;
            }
        };
        let names: BTreeSet<String> = String::from_utf8_lossy(&out.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        let hits: Vec<&String> = names.iter().filter(|p| forbidden(p)).collect();
        assert!(hits.is_empty(), "{} history holds instance files: {:?}", repo.display(), hits);
        eprintln!("{}: {} paths in history, none instance state", repo.display(), names.len());
    }
}

// ---------------------------------------------------------------- S5

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

#[test]
fn s5_webhook_refusals_are_identical_and_not_usefully_timed() {
    let inst = start();
    let mut admin = inst.login_admin();
    let hook = save_full(&mut admin, &json!({"name": "Hook", "trigger": {"kind": "webhook"}, "steps": [
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]}));
    let (aid, token) = (hook.get_object("data").get_string("id"), hook.get_string("token"));
    let manual = save(&mut admin, &json!({"name": "Manual", "steps": []}));
    // Another real token, same length: right length, wrong value.
    let other = save_full(&mut admin, &json!({"name": "Other", "trigger": {"kind": "webhook"}, "steps": []})).get_string("token");
    let mut flipped = token.clone();
    let last = flipped.pop().unwrap();
    flipped.push(if last == 'A' { 'B' } else { 'A' });
    let unknown = format!("{}x", &aid[..aid.len() - 1]);

    let cases: Vec<(&str, String, Vec<(&str, String)>, &str)> = vec![
        ("unknown id", unknown.clone(), vec![("X-Automations-Token", token.clone())], "POST"),
        ("wrong token", aid.clone(), vec![("X-Automations-Token", other.clone())], "POST"),
        ("token off by one char", aid.clone(), vec![("X-Automations-Token", flipped.clone())], "POST"),
        ("no token", aid.clone(), vec![], "POST"),
        ("not a webhook automation", manual.clone(), vec![("X-Automations-Token", token.clone())], "POST"),
        ("GET not allowed", aid.clone(), vec![("X-Automations-Token", token.clone())], "GET"),
        ("bad id", "../x".into(), vec![("X-Automations-Token", token.clone())], "POST"),
    ];
    let mut anon = inst.client();
    let mut shape = None;
    for (what, id, headers, method) in &cases {
        let h: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let body: Option<&[u8]> = if *method == "GET" { None } else { Some(b"{}") };
        let r = anon.request(method, &format!("/automations/webhook?id={}", encode(id)), &h, body);
        let mut hs: Vec<(String, String)> = r.headers.iter().filter(|(k, _)| k != "date").cloned().collect();
        hs.sort();
        let s = (r.status, r.text(), hs);
        assert_eq!(s.0, 404, "{}: {}", what, s.1);
        match &shape {
            None => shape = Some(s),
            Some(first) => assert_eq!(&s, first, "{} answers differently", what),
        }
    }
    assert_eq!(shape.unwrap().1.trim(), r#"{"status":"err","msg":"Not found"}"#);

    // Timing: interleave unknown-id and wrong-token requests and compare
    // medians. A difference this small can't be told apart from loopback
    // jitter over a network, so it can't be used to probe ids or tokens.
    let mut t_unknown = Vec::new();
    let mut t_wrong = Vec::new();
    let mut t_flipped = Vec::new();
    for i in 0..600 {
        let (id, tok, into) = match i % 3 {
            0 => (&unknown, &token, &mut t_unknown),
            1 => (&aid, &other, &mut t_wrong),
            _ => (&aid, &flipped, &mut t_flipped),
        };
        let t0 = Instant::now();
        let r = anon.request("POST", &format!("/automations/webhook?id={}", id), &[("X-Automations-Token", tok)], Some(b"{}"));
        into.push(t0.elapsed().as_secs_f64() * 1e6);
        assert_eq!(r.status, 404);
    }
    let (mu, mw, mf) = (median(t_unknown), median(t_wrong), median(t_flipped));
    eprintln!("S5 medians (µs): unknown id {:.0}, wrong token {:.0}, token off by one {:.0}", mu, mw, mf);
    assert!((mw - mf).abs() < 300.0, "wrong token vs nearly-right token: {:.0} vs {:.0} µs", mw, mf);
    assert!((mw - mu).abs() < 1000.0, "unknown id vs wrong token: {:.0} vs {:.0} µs", mu, mw);
    assert_eq!(runs_of(&mut admin, &aid).len(), 0, "no request started a run");
}

// ---------------------------------------------------------------- S6

#[cfg(unix)]
#[test]
fn s6_vault_files_are_600_and_the_data_folder_700() {
    use std::os::unix::fs::PermissionsExt;
    let inst = start();
    let mut admin = inst.login_admin();
    vault_set(&mut admin, "s6", &secret_value());
    let aid = save(&mut admin, &json!({"name": "S6", "steps": [{"id": "s1", "kind": "script",
        "params": {"shell": "sh", "script": "echo hi"}}]}));
    let rid = run_now(&mut admin, &aid, "");
    wait(&mut admin, &rid);
    let mode = |p: PathBuf| fs::metadata(&p).unwrap_or_else(|e| panic!("{}: {}", p.display(), e)).permissions().mode() & 0o777;
    let d = inst.data_dir();
    assert_eq!(mode(d.clone()), 0o700, "runtime/automations");
    assert_eq!(mode(d.join("vault.json")), 0o600, "vault.json");
    assert_eq!(mode(d.join("vault.key")), 0o600, "vault.key");
    // Report, not a rule: the modes of what else is in there.
    for p in all_files(&d) {
        eprintln!("S6 {:o} {}", mode(p.clone()), p.strip_prefix(&d).unwrap().display());
    }
}

#[test]
fn s8_outside_data_that_looks_like_a_template_stays_text() {
    let inst = start();
    let mut admin = inst.login_admin();
    let value = secret_value();
    vault_set(&mut admin, "s8", &value);
    let steps = |echo: &str, env: &str| json!([
        {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": echo}}},
        {"id": "s2", "kind": "script", "params": {"shell": "sh", "script": "printf '%s' \"$X\"", "env": {"X": env}}}]);
    let hook = save_full(&mut admin, &json!({"name": "Hook", "trigger": {"kind": "webhook"},
        "steps": steps("b={{trigger.body.text}} q={{trigger.query.q}} h={{trigger.headers.x-note}}", "{{trigger.body.text}}")}));
    let (aid, token) = (hook.get_object("data").get_string("id"), hook.get_string("token"));
    let ev = save(&mut admin, &json!({"name": "Event", "trigger": {"kind": "event", "app": "automations_test", "event": "ping"},
        "steps": steps("d={{trigger.data.text}}", "{{trigger.data.text}}")}));
    let tpl = "{{secret:s8}}{{steps.s0.output}}";

    let r = inst.client().request("POST", &format!("/automations/webhook?id={}&q={}", aid, encode(tpl)),
        &[("Content-Type", "application/json"), ("X-Automations-Token", &token), ("X-Note", tpl)],
        Some(json!({"text": tpl}).to_string().as_bytes()));
    assert_eq!(r.status, 202, "{}", r.text());
    let hook_run = wait(&mut admin, &r.json().get_string("run"));
    ok(&admin.exec_cmd(LIB, "test", "ping", &json!({"data": {"text": tpl}}).to_string()));
    let ev_rid = wait_runs(&mut admin, &ev, 1)[0].get_string("id");
    let ev_run = wait(&mut admin, &ev_rid);

    for (what, run, expect) in [("webhook", &hook_run, format!("b={tpl} q={tpl} h={tpl}")), ("event", &ev_run, format!("d={tpl}"))] {
        assert_eq!(run.get_string("status"), "ok", "{}: {}", what, run.to_string());
        let echoed = step(run, 0).get_object("output").get_object("data").get_string("value");
        assert_eq!(echoed, expect, "{}: the command step got the text as sent", what);
        assert_eq!(step(run, 1).get_object("output").get_string("stdout"), tpl, "{}: the script got the text as sent", what);
        let text = run.to_string();
        assert!(forms_in(&text, &value).is_empty() && !text.contains("••••"), "{}: no secret was resolved: {}", what, text);
    }
    assert!(leaks(&inst.dir, &value).is_empty());
}
