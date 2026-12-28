//! The beginner flow's engine (7-BEGINNER B1): Run up to here (a run up to
//! a step), its label in run summaries, and the sentence (`describe`).

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::time::{Duration, Instant};

fn ok(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

fn save(c: &mut Client, json: &str) -> String {
    let r = c.call("automations", "save", &[("automation", json), ("regenerate_token", "false")]);
    ok(&r).get_object("data").get_string("id")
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

/// Run up to here, as the editor calls it: automations.run with until, watched.
fn try_until(c: &mut Client, aid: &str, until: &str) -> Response {
    let args = format!(r#"{{"id":"{}","example":null,"until":"{}","watching":true,"nn_sessionid":""}}"#, aid, until);
    c.exec_cmd("automations", "automations", "run", &args)
}

/// Run from the list: automations.run, not watched.
fn run_from_list(c: &mut Client, aid: &str) -> Response {
    let args = format!(r#"{{"id":"{}","example":null,"until":null,"watching":false,"nn_sessionid":""}}"#, aid);
    c.exec_cmd("automations", "automations", "run", &args)
}

fn runs_of(c: &mut Client, aid: &str) -> ndata::dataarray::DataArray {
    let args = format!(r#"{{"automation":"{}","status":null,"limit":50,"before":null}}"#, aid);
    ok(&c.exec_cmd("automations", "runs", "list", &args)).get_array("data")
}

fn echo(id: &str, name: &str, v: i64) -> String {
    format!(r#"{{"id":"{}","name":"{}","kind":"command","params":{{"lib":"automations","ctl":"test","cmd":"echo","params":{{"value":{}}}}}}}"#, id, name, v)
}

fn start() -> Instance {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

#[test]
fn b01_run_up_to_here_runs_up_to_its_step_and_says_so() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"Three","trigger":{{"kind":"manual"}},"steps":[{},{},{}]}}"#,
                                    echo("s1", "One", 1), echo("s2", "Two", 2), echo("s3", "Three", 3)));
    let rid = ok(&try_until(&mut c, &aid, "s2")).get_object("data").get_string("id");
    let run = wait(&mut c, &rid);
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    let steps = run.get_array("steps");
    assert_eq!(steps.get_object(0).get_string("status"), "ok");
    assert_eq!(steps.get_object(1).get_string("status"), "ok");
    assert_eq!(steps.get_object(2).get_string("status"), "skipped");
    assert!(steps.get_object(2).get_string("error").contains("this run stopped after step Two"), "{}", run.to_string());
    assert_eq!(run.get_string("note"), "Stopped after step Two (Run up to here).");
    assert_eq!(run.get_object("trigger").get_string("until"), "s2");

    // The run list says how each started: "run up to 2", then "run".
    let r = run_from_list(&mut c, &aid);
    let real = ok(&r).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &real).get_string("status"), "ok");
    let rows = runs_of(&mut c, &aid);
    let label = |id: &str| rows.objects().iter().map(|x| x.object()).find(|x| x.get_string("id") == id).unwrap().get_string("label");
    assert_eq!(label(&rid), "run up to 2");
    assert_eq!(label(&real), "run");
    assert!(rows.objects().iter().all(|x| !x.object().has("test")));
}

#[test]
fn b02_run_up_to_an_unknown_step_is_refused() {
    let inst = start();
    let mut c = inst.login_admin();
    let aid = save(&mut c, &format!(r#"{{"name":"One","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "One", 1)));
    let j = try_until(&mut c, &aid, "s9").json();
    assert_eq!(j.get_string("status"), "err");
    assert!(j.get_string("msg").contains("no step s9"), "{}", j.to_string());
    assert_eq!(runs_of(&mut c, &aid).len(), 0);
}

#[test]
fn b03_a_failed_run_up_to_here_does_not_start_on_failure() {
    let inst = start();
    let mut c = inst.login_admin();
    let tell = save(&mut c, &format!(r#"{{"name":"Tell","trigger":{{"kind":"manual"}},"steps":[{}]}}"#, echo("s1", "Say", 1)));
    let fail = r#"{"id":"s1","name":"Break","kind":"command","params":{"lib":"automations","ctl":"test","cmd":"fail","params":{"msg":"boom"}}}"#;
    let aid = save(&mut c, &format!(r#"{{"name":"Breaks","trigger":{{"kind":"manual"}},"on_failure":"{}","steps":[{},{}]}}"#,
                                    tell, fail, echo("s2", "After", 2)));
    let rid = ok(&try_until(&mut c, &aid, "s1")).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &rid).get_string("status"), "failed");
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(runs_of(&mut c, &tell).len(), 0, "Run up to here started on_failure");

    // A run from the list does start it.
    let r = run_from_list(&mut c, &aid);
    let real = ok(&r).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &real).get_string("status"), "failed");
    let end = Instant::now() + Duration::from_secs(30);
    while runs_of(&mut c, &tell).len() == 0 {
        assert!(Instant::now() < end, "on_failure never started");
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn b04_describe_and_the_list_say_the_same_sentence() {
    let inst = start();
    let mut c = inst.login_admin();
    let rec = format!(r#"{{"name":"Nightly","trigger":{{"kind":"schedule","every":{{"n":1,"unit":"days"}},"at":"02:00"}},"steps":[{},{}]}}"#,
                      echo("s1", "Zip Documents", 1), echo("s2", "", 2));
    let d = ok(&c.exec_cmd("automations", "automations", "describe", &format!(r#"{{"automation":{}}}"#, rec))).get_object("data");
    assert_eq!(d.get_string("sentence"), "Every day at 2:00, zip Documents, then run echo.");
    assert_eq!(d.get_array("parts").get_object(0).get_string("kind"), "trigger");
    let aid = save(&mut c, &rec);
    let list = ok(&c.exec_cmd("automations", "automations", "list", "{}")).get_array("data");
    let row = list.objects().iter().map(|x| x.object()).find(|x| x.get_string("id") == aid).unwrap();
    assert_eq!(row.get_string("sentence"), d.get_string("sentence"));
    // Not JSON: a sentence, not a crash.
    let bad = c.exec_cmd("automations", "automations", "describe", r#"{"automation":"not json"}"#).json();
    assert_eq!(bad.get_string("status"), "err");
}

// ---- AUTO-09: the backup recipe's "post to a chat if it fails" ----

/// A chat's incoming webhook: keeps each request body it gets.
fn chat_hook() -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use std::io::{Read, Write};
    let got = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let keep = got.clone();
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
            let mut head = Vec::new();
            let mut b = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if s.read(&mut b).unwrap_or(0) == 0 { break; }
                head.push(b[0]);
            }
            let text = String::from_utf8_lossy(&head).to_lowercase();
            let len = text.lines().find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
            let mut body = vec![0u8; len];
            let _ = s.read_exact(&mut body);
            keep.lock().unwrap().push(String::from_utf8_lossy(&body).to_string());
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        }
    });
    (port, got)
}

/// AUTO-09: the backup recipe with "post to a chat if it fails" saves two
/// automations, the second first (the records are the ones the page's
/// recipe builds and saves, in its order), with the backup's on_failure
/// naming the second. When the backup fails, the second starts and posts
/// the failure to the chat; when it works, nothing is posted.
#[test]
fn b05_backup_recipe_posts_its_failure_to_the_chat() {
    let inst = start();
    let mut c = inst.login_admin();
    let (port, got) = chat_hook();
    let hook = format!("http://127.0.0.1:{}/hook", port);
    let tmp = inst.data_dir().join("b05");
    std::fs::create_dir_all(tmp.join("photos")).unwrap();
    std::fs::write(tmp.join("photos").join("a.txt"), "a").unwrap();
    std::fs::create_dir_all(tmp.join("backups")).unwrap();
    let path = |p: &std::path::Path| p.to_string_lossy().replace('\\', "/");
    // 1. The failure message (the page's companion: a manual trigger, one chat step).
    let tell = format!(r#"{{"name":"Back up photos: tell me it failed","trigger":{{"kind":"manual"}},"steps":[
        {{"id":"s1","name":"Post to 127.0.0.1","kind":"http","peer":null,"when":null,"continue_on_error":false,"retries":0,"timeout_secs":30,
          "params":{{"method":"POST","url":"{}","headers":{{}},"query":{{}},"json":{{"text":"Back up photos failed: {{{{trigger.data.error}}}}","content":"Back up photos failed: {{{{trigger.data.error}}}}"}}}}}}]}}"#, hook);
    let tell_id = save(&mut c, &tell);
    // 2. The backup, with on_failure set to the message's id.
    let backup = |src: &str| format!(r#"{{"name":"Back up photos","description":"","enabled":true,
        "trigger":{{"kind":"schedule","every":{{"n":1,"unit":"days"}},"at":"02:00"}},"concurrency":"skip","timeout_secs":7200,"on_failure":"{}",
        "steps":[{{"id":"s1","name":"Zip photos","kind":"command","peer":null,"when":null,"continue_on_error":false,"retries":0,"timeout_secs":3600,
          "params":{{"lib":"automations","ctl":"actions","cmd":"zip","params":{{"srcdir":"{}","destfile":"{}/backup-{{{{run.id}}}}.zip"}}}}}}]}}"#,
        tell_id, src, path(&tmp.join("backups")));
    let backup_id = save(&mut c, &backup(&path(&tmp.join("photos"))));
    let rec = ok(&c.exec_cmd("automations", "automations", "get", &format!(r#"{{"id":"{}"}}"#, backup_id))).get_object("data");
    assert_eq!(rec.get_string("on_failure"), tell_id, "the backup names the message as its on_failure");
    assert_eq!(rec.get_object("trigger").get_string("kind"), "schedule");

    // A backup that works posts nothing.
    let rid = ok(&run_from_list(&mut c, &backup_id)).get_object("data").get_string("id");
    assert_eq!(wait(&mut c, &rid).get_string("status"), "ok");
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(runs_of(&mut c, &tell_id).len(), 0, "the message only runs on a failure");
    assert!(got.lock().unwrap().is_empty());

    // The folder is gone: the backup fails, the message starts with the error and posts it.
    save(&mut c, &backup(&path(&tmp.join("gone"))).replacen("{\"name\"", &format!("{{\"id\":\"{}\",\"name\"", backup_id), 1));
    let rid = ok(&run_from_list(&mut c, &backup_id)).get_object("data").get_string("id");
    let failed = wait(&mut c, &rid);
    assert_eq!(failed.get_string("status"), "failed", "{}", failed.to_string());
    let end = Instant::now() + Duration::from_secs(30);
    while runs_of(&mut c, &tell_id).len() == 0 {
        assert!(Instant::now() < end, "the failure message never started");
        std::thread::sleep(Duration::from_millis(100));
    }
    let tid = runs_of(&mut c, &tell_id).get_object(0).get_string("id");
    let told = wait(&mut c, &tid);
    assert_eq!(told.get_string("status"), "ok", "{}", told.to_string());
    assert_eq!(told.get_object("trigger").get_string("kind"), "on_failure");
    assert_eq!(told.get_object("trigger").get_object("data").get_string("run"), rid);
    let posts = got.lock().unwrap().clone();
    assert_eq!(posts.len(), 1, "{:?}", posts);
    let body = DataObject::from_string(&posts[0]);
    let error = failed.get_string("error");
    assert!(!error.is_empty());
    assert!(body.get_string("text").starts_with("Back up photos failed: "), "{}", posts[0]);
    assert!(body.get_string("text").contains(&error) || body.get_string("text").contains("gone"), "the post says what went wrong: {} (run error: {})", posts[0], error);
    assert_eq!(body.get_string("text"), body.get_string("content"), "Slack reads text, Discord reads content");
}
