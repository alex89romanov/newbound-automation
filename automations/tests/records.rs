//! Automation records (1-FOUNDATION F3): R01-R09, plus the catalog.

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::fs;
use std::path::{Path, PathBuf};

const MANUAL: &str = r#"{"name":"Say hello","description":"d","steps":[
  {"id":"s1","name":"Device id","kind":"command","params":{"lib":"app","ctl":"app","cmd":"deviceid"}}]}"#;
const WEBHOOK: &str = r#"{"name":"Hook","trigger":{"kind":"webhook"},"steps":[]}"#;

fn save(c: &mut Client, json: &str) -> (Response, DataObject) {
    let r = c.call("automations", "save", &[("automation", json), ("regenerate_token", "false")]);
    let j = r.json();
    (r, j)
}

fn saved(c: &mut Client, json: &str) -> DataObject {
    let (r, j) = save(c, json);
    assert_eq!(j.get_string("status"), "ok", "save failed: {}", r.text());
    j
}

fn ok_data(r: &Response) -> DataObject {
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    j
}

fn err_msg(r: &Response) -> String {
    let j = r.json();
    assert_eq!(j.get_string("status"), "err", "expected a refusal: {}", r.text());
    j.get_string("msg")
}

fn list(c: &mut Client) -> Vec<DataObject> {
    let j = ok_data(&c.get("/automations/list"));
    let a = j.get_array("data");
    (0..a.len()).map(|i| a.get_object(i)).collect()
}

fn get(c: &mut Client, id: &str) -> DataObject {
    ok_data(&c.call("automations", "get", &[("id", id)])).get_object("data")
}

/// Every file under `dir`, relative, sorted.
fn files(dir: &Path) -> Vec<PathBuf> {
    fn walk(base: &Path, d: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else {
                    out.push(p.strip_prefix(base).unwrap().to_path_buf());
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn record_file(inst: &Instance, id: &str) -> PathBuf {
    inst.data_dir().join("automations").join(format!("{}.json", id))
}

fn fake_run(inst: &Instance, automation: &str, run: &str) -> PathBuf {
    let dir = inst.data_dir().join("runs").join(automation);
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("{}.json", run));
    fs::write(&p, format!(r#"{{"id":"{}","automation":"{}","status":"ok","started":5,"finished":6,"steps":[]}}"#, run, automation)).unwrap();
    p
}

#[test]
fn r01_save_list_get() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let rec = saved(&mut admin, MANUAL).get_object("data");
    let id = rec.get_string("id");
    assert!(!id.is_empty());

    let rows = list(&mut admin);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get_string("id"), id);
    assert_eq!(rows[0].get_string("name"), "Say hello");
    assert_eq!(rows[0].get_int("steps"), 1);
    assert_eq!(rows[0].get_string("trigger_kind"), "manual");
    assert!(rows[0].get_property("last_run").is_null());

    let g = get(&mut admin, &id);
    assert_eq!(g.get_string("owner"), "admin");
    assert!(g.get_int("created") > 0);
    assert!(g.get_int("updated") >= g.get_int("created"));
    assert_eq!(g.get_object("trigger").get_string("kind"), "manual");
    let step = g.get_array("steps").get_object(0);
    assert_eq!(step.get_object("params").get_string("cmd"), "deviceid");

    // Replacing keeps id and created, moves updated.
    let again = format!(r#"{{"id":"{}","name":"Renamed","steps":[]}}"#, id);
    let r2 = saved(&mut admin, &again).get_object("data");
    assert_eq!(r2.get_string("id"), id);
    assert_eq!(r2.get_int("created"), g.get_int("created"));
    assert_eq!(get(&mut admin, &id).get_string("name"), "Renamed");
    assert_eq!(list(&mut admin).len(), 1);

    // An unknown id is not created on replace.
    let (r, _) = save(&mut admin, r#"{"id":"nosuchautomation","name":"x"}"#);
    assert!(err_msg(&r).contains("no automation"), "{}", r.text());
}

#[test]
fn r02_bad_ids_are_refused_and_nothing_is_written() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    // Let the data folder exist first, so creating it is not a difference.
    ok_data(&admin.get("/automations/list"));
    let before = files(&inst.dir.join("runtime"));
    let before_data = files(&inst.dir.join("data"));

    for bad in ["../x", "a/b", ""] {
        let as_id = format!(r#"{{"id":"{}","name":"x"}}"#, bad);
        let (r, _) = save(&mut admin, &as_id);
        err_msg(&r);
        let as_step = format!(r#"{{"name":"x","steps":[{{"id":"{}","kind":"command"}}]}}"#, bad);
        let (r, _) = save(&mut admin, &as_step);
        assert!(err_msg(&r).starts_with("Step 1"), "{}", r.text());
        let as_on_failure = format!(r#"{{"name":"x","on_failure":"{}/y"}}"#, bad);
        let (r, _) = save(&mut admin, &as_on_failure);
        err_msg(&r);
        for cmd in ["get", "delete", "duplicate"] {
            let r = admin.call("automations", cmd, &[("id", bad), ("delete_runs", "true")]);
            err_msg(&r);
        }
        let r = admin.call("automations", "set_enabled", &[("id", bad), ("enabled", "false")]);
        err_msg(&r);
    }
    assert_eq!(files(&inst.dir.join("runtime")), before);
    assert_eq!(files(&inst.dir.join("data")), before_data);
    assert!(list(&mut admin).is_empty());
}

#[test]
fn r03_an_unknown_step_kind_is_refused_naming_the_step() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let (r, _) = save(&mut admin, r#"{"name":"x","steps":[
        {"id":"s1","kind":"command"},{"id":"s2","name":"Make tea","kind":"teapot"}]}"#);
    let msg = err_msg(&r);
    assert!(msg.contains("Step 2") && msg.contains("s2") && msg.contains("teapot"), "{}", msg);
    let (r, _) = save(&mut admin, r#"{"name":"x","steps":[{"id":"s1"}]}"#);
    assert!(err_msg(&r).contains("Step 1"), "{}", r.text());
    let (r, _) = save(&mut admin, r#"{"name":"x","trigger":{"kind":"sometimes"}}"#);
    assert!(err_msg(&r).contains("sometimes"), "{}", r.text());
    assert!(list(&mut admin).is_empty());
}

#[test]
fn r04_set_enabled() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let id = saved(&mut admin, MANUAL).get_object("data").get_string("id");
    let before = get(&mut admin, &id);
    assert!(before.get_boolean("enabled"));

    let r = admin.call("automations", "set_enabled", &[("id", &id), ("enabled", "false")]);
    assert!(!ok_data(&r).get_object("data").get_boolean("enabled"), "{}", r.text());
    assert!(!list(&mut admin)[0].get_boolean("enabled"));

    let mut after = get(&mut admin, &id);
    assert!(!after.get_boolean("enabled"));
    // Nothing else changed except the update time.
    let mut b = before.deep_copy();
    for o in [&mut b, &mut after] {
        o.remove_property("enabled");
        o.remove_property("updated");
    }
    assert_eq!(b.to_string(), after.to_string());

    let r = admin.call("automations", "set_enabled", &[("id", &id), ("enabled", "true")]);
    assert!(ok_data(&r).get_object("data").get_boolean("enabled"));
    // A missing value is refused, not read as false.
    let r = admin.call("automations", "set_enabled", &[("id", &id)]);
    err_msg(&r);
    assert!(get(&mut admin, &id).get_boolean("enabled"));
}

#[test]
fn r05_duplicate() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let src = saved(&mut admin, WEBHOOK).get_object("data");
    let id = src.get_string("id");
    let r = admin.call("automations", "duplicate", &[("id", &id)]);
    let copy = ok_data(&r).get_object("data");
    let cid = copy.get_string("id");
    assert_ne!(cid, id);
    assert_eq!(copy.get_string("name"), "Hook (copy)");
    assert!(!copy.get_boolean("enabled"));
    assert!(!r.json().has("token"), "a copy gets no token: {}", r.text());
    assert!(!copy.get_object("trigger").get_boolean("has_token"));
    let on_disk = fs::read_to_string(record_file(&inst, &cid)).unwrap();
    assert!(!on_disk.contains("token_hash"), "{}", on_disk);
    assert_eq!(list(&mut admin).len(), 2);
}

#[test]
fn r06_delete_keeps_runs_unless_asked() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let a = saved(&mut admin, MANUAL).get_object("data").get_string("id");
    let run = fake_run(&inst, &a, "r1");
    let row = list(&mut admin).remove(0);
    assert_eq!(row.get_object("last_run").get_string("id"), "r1");
    assert_eq!(row.get_object("last_run").get_string("status"), "ok");

    let r = admin.call("automations", "delete", &[("id", &a), ("delete_runs", "false")]);
    assert!(!ok_data(&r).get_object("data").get_boolean("runs_deleted"));
    assert!(list(&mut admin).is_empty());
    assert!(!record_file(&inst, &a).exists());
    assert!(run.is_file(), "the run history is kept");
    // Deleting again says it isn't there.
    let r = admin.call("automations", "delete", &[("id", &a), ("delete_runs", "false")]);
    assert!(err_msg(&r).contains("no automation"));

    let b = saved(&mut admin, MANUAL).get_object("data").get_string("id");
    let run_b = fake_run(&inst, &b, "r2");
    let r = admin.call("automations", "delete", &[("id", &b), ("delete_runs", "true")]);
    assert!(ok_data(&r).get_object("data").get_boolean("runs_deleted"));
    assert!(!run_b.exists() && !run_b.parent().unwrap().exists());
    assert!(run.is_file(), "another automation's runs are untouched");
}

#[test]
fn r07_every_command_is_admin_only() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let id = saved(&mut admin, MANUAL).get_object("data").get_string("id");
    let before = files(&inst.data_dir());
    let mut user = inst.login_user();
    let mut anon = inst.client();
    for (who, c) in [("tester", &mut user), ("anonymous", &mut anon)] {
        for cmd in ["list", "get", "save", "delete", "set_enabled", "duplicate", "catalog"] {
            let r = c.call("automations", cmd, &[
                ("id", &id), ("automation", MANUAL), ("regenerate_token", "false"),
                ("enabled", "false"), ("delete_runs", "true")]);
            let msg = err_msg(&r);
            assert!(msg.starts_with("UNAUTHORIZED"), "{} ran {}: {}", who, cmd, r.text());
        }
        let r = c.exec_cmd("automations", "engine", "files", "{}");
        assert_eq!(r.json().get_string("status"), "err", "{} ran engine.files: {}", who, r.text());
    }
    assert_eq!(files(&inst.data_dir()), before);
    assert!(get(&mut admin, &id).get_boolean("enabled"));
}

#[test]
fn r08_webhook_token_is_returned_once_and_only_its_hash_is_kept() {
    use sha2::{Digest, Sha256};
    let hex = |s: &str| -> String { Sha256::digest(s.as_bytes()).iter().map(|b| format!("{:02x}", b)).collect() };

    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let j = saved(&mut admin, WEBHOOK);
    let token = j.get_string("token");
    assert_eq!(token.len(), 43, "32 random bytes, base64url");
    assert!(token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    let id = j.get_object("data").get_string("id");

    let r = admin.call("automations", "get", &[("id", &id)]);
    let t = r.text();
    assert!(!t.contains(&token) && !t.contains("token_hash") && !t.contains(&hex(&token)), "{}", t);
    assert!(ok_data(&r).get_object("data").get_object("trigger").get_boolean("has_token"));
    assert!(!admin.get("/automations/list").text().contains(&token));

    let on_disk = fs::read_to_string(record_file(&inst, &id)).unwrap();
    assert!(!on_disk.contains(&token), "the token itself is never stored");
    let rec = DataObject::from_string(&on_disk);
    assert_eq!(rec.get_object("trigger").get_string("token_hash"), hex(&token));

    // Saving again keeps the token and returns none, even if the client
    // sends a hash of its own.
    let again = format!(r#"{{"id":"{}","name":"Hook","trigger":{{"kind":"webhook","token_hash":"0000"}}}}"#, id);
    let j2 = saved(&mut admin, &again);
    assert!(!j2.has("token"));
    let rec = DataObject::from_string(&fs::read_to_string(record_file(&inst, &id)).unwrap());
    assert_eq!(rec.get_object("trigger").get_string("token_hash"), hex(&token));

    // Regenerating makes a new one.
    let r = admin.call("automations", "save", &[("automation", &again), ("regenerate_token", "true")]);
    let token2 = ok_data(&r).get_string("token");
    assert_ne!(token2, token);
    let rec = DataObject::from_string(&fs::read_to_string(record_file(&inst, &id)).unwrap());
    assert_eq!(rec.get_object("trigger").get_string("token_hash"), hex(&token2));

    // Switching away from webhook drops the hash.
    let manual = format!(r#"{{"id":"{}","name":"Hook","trigger":{{"kind":"manual"}}}}"#, id);
    saved(&mut admin, &manual);
    assert!(!fs::read_to_string(record_file(&inst, &id)).unwrap().contains("token_hash"));
}

#[test]
fn r09_record_files_are_written_atomically_as_json() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let mut ids = Vec::new();
    for _ in 0..3 {
        ids.push(saved(&mut admin, MANUAL).get_object("data").get_string("id"));
    }
    for id in &ids {
        let again = format!(r#"{{"id":"{}","name":"Again","steps":[]}}"#, id);
        saved(&mut admin, &again);
    }
    let dir = inst.data_dir().join("automations");
    let mut names: Vec<String> = fs::read_dir(&dir).unwrap().flatten()
        .map(|e| e.file_name().to_string_lossy().to_string()).collect();
    names.sort();
    let mut want: Vec<String> = ids.iter().map(|i| format!("{}.json", i)).collect();
    want.sort();
    assert_eq!(names, want, "only the records, no temp files");
    for id in &ids {
        let text = fs::read_to_string(dir.join(format!("{}.json", id))).unwrap();
        let o = DataObject::try_from_string(&text).expect("valid JSON");
        assert_eq!(&o.get_string("id"), id);
        assert_eq!(o.get_string("name"), "Again");
    }
}

#[test]
fn catalog_offers_what_this_instance_has() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let d = ok_data(&admin.call("automations", "catalog", &[])).get_object("data");
    let kinds: Vec<String> = (0..d.get_array("triggers").len())
        .map(|i| d.get_array("triggers").get_object(i).get_string("kind")).collect();
    assert_eq!(kinds, ["manual", "schedule", "event", "webhook"]);
    let steps = d.get_array("steps");
    let avail = |k: &str| (0..steps.len()).map(|i| steps.get_object(i))
        .find(|s| s.get_string("kind") == k).unwrap().get_boolean("available");
    assert!(avail("command") && avail("condition"));
    let cmds = d.get_array("commands");
    let deviceid = (0..cmds.len()).map(|i| cmds.get_object(i))
        .find(|c| c.get_string("lib") == "app" && c.get_string("ctl") == "app" && c.get_string("cmd") == "deviceid");
    assert!(deviceid.is_some(), "app.app.deviceid is offered");
    let save = (0..cmds.len()).map(|i| cmds.get_object(i))
        .find(|c| c.get_string("lib") == "automations" && c.get_string("cmd") == "save").unwrap();
    let params = save.get_array("params");
    let names: Vec<String> = (0..params.len()).map(|i| params.get_object(i).get_string("name")).collect();
    assert_eq!(names, ["automation", "regenerate_token"], "nn_sessionid is never offered");
    assert!(d.get_string("events_note").contains("fire_event"));
    assert!(d.get_array("peers").len() == 0 && d.has("peers_note"), "no Peers app in a test instance");
}
