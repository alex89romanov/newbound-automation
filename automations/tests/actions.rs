//! automations.actions (7-BEGINNER B2): browse, disks, check_site,
//! peer_online and zip over HTTP, and a check used by a condition.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn start() -> Instance {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

fn act(c: &mut Client, cmd: &str, args: &str) -> DataObject {
    c.exec_cmd("automations", "actions", cmd, args).json()
}

/// Step commands answer FLAT, fields at the top (what a template reads as
/// steps.<id>.output.<field>).
fn data(j: &DataObject) -> DataObject {
    assert_eq!(j.get_string("status"), "ok", "{}", j.to_string());
    assert!(!j.has("data"), "fields belong at the top level: {}", j.to_string());
    j.clone()
}

/// A local server answering every request with `status`.
fn site(status: &'static str) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let mut s = s;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let _ = s.write_all(format!("HTTP/1.1 {}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok", status).as_bytes());
        }
    });
    format!("http://127.0.0.1:{}/", port)
}

fn closed_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn esc(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "\\\\")
}

#[test]
fn a01_browse_lists_a_folder_and_the_places() {
    let inst = start();
    let mut c = inst.login_admin();
    let d = inst.dir.join("tmp").join("browse");
    std::fs::create_dir_all(d.join("Sub")).unwrap();
    std::fs::write(d.join("file.txt"), b"abc").unwrap();
    let o = data(&act(&mut c, "browse", &format!(r#"{{"path":"{}"}}"#, esc(&d))));
    assert_eq!(o.get_array("folders").get_object(0).get_string("name"), "Sub");
    assert_eq!(o.get_array("files").get_object(0).get_int("size"), 3);
    let places = data(&act(&mut c, "browse", r#"{"path":null}"#));
    assert!(places.get_boolean("places") && places.get_array("folders").len() > 0);
    let bad = act(&mut c, "browse", &format!(r#"{{"path":"{}"}}"#, esc(&d.join("nope"))));
    assert_eq!(bad.get_string("status"), "err");
    assert!(bad.get_string("msg").contains("isn't a folder"), "{}", bad.to_string());
}

#[test]
fn a02_disks_answer_both_ways_and_add_up() {
    let inst = start();
    let mut c = inst.login_admin();
    let o = data(&act(&mut c, "disks", r#"{"warn_percent":null}"#));
    let disks = o.get_array("disks");
    assert!(disks.len() > 0);
    for d in disks.objects() {
        let d = d.object();
        assert!(d.get_float("free_gb") <= d.get_float("total_gb") + 0.1, "{}", d.to_string());
        let u = d.get_float("used_percent");
        assert!((0.0..=100.0).contains(&u), "{}", d.to_string());
    }
    assert_ne!(o.get_boolean("any_over"), o.get_boolean("none_over"));
    let all = data(&act(&mut c, "disks", r#"{"warn_percent":"0.001"}"#));
    assert!(all.get_boolean("any_over"));
    let bad = act(&mut c, "disks", r#"{"warn_percent":"lots"}"#);
    assert_eq!(bad.get_string("status"), "err");
}

#[test]
fn a03_check_site_says_up_and_down() {
    let inst = start();
    let mut c = inst.login_admin();
    let up = data(&act(&mut c, "check_site", &format!(r#"{{"url":"{}","timeout_secs":5}}"#, site("200 OK"))));
    assert!(up.get_boolean("up") && !up.get_boolean("down") && up.get_int("http_status") == 200, "{}", up.to_string());
    let err = data(&act(&mut c, "check_site", &format!(r#"{{"url":"{}","timeout_secs":5}}"#, site("503 Service Unavailable"))));
    assert!(err.get_boolean("down") && err.get_int("http_status") == 503, "{}", err.to_string());
    let gone = data(&act(&mut c, "check_site", &format!(r#"{{"url":"http://127.0.0.1:{}/","timeout_secs":3}}"#, closed_port())));
    assert!(gone.get_boolean("down") && gone.get_property("http_status").is_null(), "{}", gone.to_string());
    let bad = act(&mut c, "check_site", r#"{"url":"file:///etc/passwd","timeout_secs":3}"#);
    assert_eq!(bad.get_string("status"), "err");
}

#[test]
fn a04_zip_writes_a_new_file_and_refuses_the_rest() {
    let inst = start();
    let mut c = inst.login_admin();
    let d = inst.dir.join("tmp").join("zip");
    std::fs::create_dir_all(d.join("src/inner")).unwrap();
    std::fs::write(d.join("src/inner/a.txt"), b"hello").unwrap();
    let dest = d.join("out.zip");
    let args = format!(r#"{{"srcdir":"{}","destfile":"{}"}}"#, esc(&d.join("src")), esc(&dest));
    let o = data(&act(&mut c, "zip", &args));
    assert!(o.get_boolean("ok") && o.get_int("files") == 1 && o.get_int("bytes") > 0, "{}", o.to_string());
    assert!(dest.is_file());
    let again = act(&mut c, "zip", &args);
    assert!(again.get_string("msg").contains("already exists"), "{}", again.to_string());
    let rel = act(&mut c, "zip", &format!(r#"{{"srcdir":"{}","destfile":"out2.zip"}}"#, esc(&d.join("src"))));
    assert!(rel.get_string("msg").contains("full path"), "{}", rel.to_string());
}

#[test]
fn a05_an_unknown_machine_is_a_sentence() {
    let inst = start();
    let mut c = inst.login_admin();
    let o = act(&mut c, "peer_online", r#"{"peer":"not-a-peer"}"#);
    assert_eq!(o.get_string("status"), "err");
    assert!(o.get_string("msg").contains("isn't one of your machines"), "{}", o.to_string());
}

#[test]
fn a06_a_condition_can_use_down() {
    let inst = start();
    let mut c = inst.login_admin();
    let url = site("200 OK");
    let rec = format!(r#"{{"name":"Site watch","trigger":{{"kind":"manual"}},"steps":[
        {{"id":"s1","name":"Open my website","kind":"command","params":{{"lib":"automations","ctl":"actions","cmd":"check_site","params":{{"url":"{}","timeout_secs":5}}}}}},
        {{"id":"s2","name":"Only if it's down","kind":"condition","when":"{{{{steps.s1.output.down}}}}"}},
        {{"id":"s3","name":"Tell me","kind":"command","params":{{"lib":"automations","ctl":"test","cmd":"echo","params":{{"value":1}}}}}}]}}"#, url);
    let r = c.call("automations", "save", &[("automation", rec.as_str()), ("regenerate_token", "false")]);
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    let aid = j.get_object("data").get_string("id");
    let rr = c.exec_cmd("automations", "automations", "run_now", &format!(r#"{{"id":"{}","data":null,"nn_sessionid":""}}"#, aid)).json();
    let rid = rr.get_object("data").get_string("id");
    let end = Instant::now() + Duration::from_secs(60);
    let run = loop {
        let g = c.exec_cmd("automations", "runs", "get", &format!(r#"{{"run":"{}"}}"#, rid)).json().get_object("data");
        let st = g.get_string("status");
        if st != "running" && st != "queued" { break g; }
        assert!(Instant::now() < end, "run did not end");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert_eq!(run.get_string("status"), "ok", "{}", run.to_string());
    assert_eq!(run.get_array("steps").get_object(2).get_string("status"), "skipped", "{}", run.to_string());
}
