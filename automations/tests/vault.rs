//! The vault (3-VAULT-MCP V1, V2): V01-V07 over HTTP.
//!
//! Every instance here is forced to the file key store
//! (NEWBOUND_AUTOMATIONS_KEY_STORE=file), so these tests never touch the
//! OS keychain. The keychain path is covered by the unit tests in
//! automations.vault.core (a fake keychain, and one ignored test that uses a
//! throwaway OS keychain entry).

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::fs;
use std::path::{Path, PathBuf};

fn start() -> Instance {
    std::env::set_var("NEWBOUND_AUTOMATIONS_KEY_STORE", "file");
    Instance::start()
}

fn vault(c: &mut Client, cmd: &str, args: &str) -> (Response, DataObject) {
    let r = c.exec_cmd("automations", "vault", cmd, args);
    let j = r.json();
    (r, j)
}

fn ok(r: &(Response, DataObject)) -> DataObject {
    assert_eq!(r.1.get_string("status"), "ok", "{}", r.0.text());
    r.1.clone()
}

fn err(r: &(Response, DataObject)) -> String {
    assert_eq!(r.1.get_string("status"), "err", "expected a refusal: {}", r.0.text());
    r.1.get_string("msg")
}

fn set_args(name: &str, kind: &str, value: &str, note: &str) -> String {
    let mut o = DataObject::new();
    o.put_string("name", name);
    o.put_string("kind", kind);
    o.put_string("value", value);
    o.put_string("note", note);
    o.put_string("nn_sessionid", "");
    o.to_string()
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                files(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

/// Every file of the instance outside its store and crate (runtime,
/// users, tmp, the server log, ...) whose bytes contain `needle`.
fn files_containing(inst: &Instance, needle: &str) -> Vec<PathBuf> {
    let mut all = Vec::new();
    if let Ok(rd) = fs::read_dir(&inst.dir) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if name != "data" && name != "automations" {
                    files(&p, &mut all);
                }
            } else {
                all.push(p);
            }
        }
    }
    all.into_iter()
        .filter(|p| fs::read(p).map(|b| b.windows(needle.len()).any(|w| w == needle.as_bytes())).unwrap_or(false))
        .collect()
}

#[test]
fn v01_set_and_list_never_show_the_value() {
    let inst = start();
    let mut c = inst.login_admin();
    let value = format!("val-{}", random_token());
    let r = vault(&mut c, "set", &set_args("github_token", "token", &value, "for the nightly job"));
    let j = ok(&r);
    assert!(!r.0.text().contains(&value), "set echoed the value");
    assert_eq!(j.get_string("name"), "github_token");
    assert_eq!(j.get_string("key_store"), "file");

    let r = vault(&mut c, "list", "{}");
    let j = ok(&r);
    assert!(!r.0.text().contains(&value), "list showed the value");
    assert_eq!(j.get_string("key_store"), "file");
    let e = j.get_array("entries");
    assert_eq!(e.len(), 1);
    let e = e.get_object(0);
    assert_eq!(e.get_string("name"), "github_token");
    assert_eq!(e.get_string("kind"), "token");
    assert_eq!(e.get_string("note"), "for the nightly job");
    assert_eq!(e.get_string("by"), "admin");
    assert!(!e.has("ciphertext") && !e.has("nonce") && !e.has("value"));
    assert_eq!(e.get_array("used_by").len(), 0);

    // Nothing on disk outside the store holds the plaintext: not the
    // vault, not the server log, not a session file.
    let leaks = files_containing(&inst, &value);
    assert!(leaks.is_empty(), "plaintext found in {:?}", leaks);
    assert!(inst.data_dir().join("vault.json").is_file());
}

#[test]
fn v02_resolve_and_name_binding() {
    // resolve() is the engine's Rust hook, not a command; the in-store
    // self-checks exercise it (and the AEAD name binding) inside the
    // instance, and the unit tests run the same checks.
    let inst = start();
    let mut c = inst.login_admin();
    let j = ok(&vault(&mut c, "test_vault", "{}"));
    let checks = j.get_array("checks");
    let mut failed = Vec::new();
    for i in 0..checks.len() {
        let ch = checks.get_object(i);
        if ch.get_string("level") != "ok" {
            failed.push(ch.get_string("check"));
        }
    }
    assert!(j.get_boolean("all_ok"), "failed: {:?}", failed);
    let names: Vec<String> = (0..checks.len()).map(|i| checks.get_object(i).get_string("check")).collect();
    assert!(names.iter().any(|n| n.contains("resolve gives the value back")));
    assert!(names.iter().any(|n| n.contains("copied under another name fails to decrypt")));
}

#[test]
fn v03_file_store_key_is_private() {
    let inst = start();
    let mut c = inst.login_admin();
    let j = ok(&vault(&mut c, "list", "{}"));
    assert_eq!(j.get_string("key_store"), "none", "no key before the first secret");
    assert!(!inst.data_dir().join("vault.key").exists());
    ok(&vault(&mut c, "set", &set_args("pg", "password", &random_token(), "")));
    let key = inst.data_dir().join("vault.key");
    assert!(key.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&key).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::metadata(inst.data_dir().join("vault.json")).unwrap().permissions().mode() & 0o777, 0o600);
    }
    let v = fs::read_to_string(inst.data_dir().join("vault.json")).unwrap();
    let v = DataObject::from_string(&v);
    assert_eq!(v.get_string("key_store"), "file");
    assert_eq!(v.get_int("version"), 1);
    let e = v.get_object("entries").get_object("pg");
    assert!(e.has("nonce") && e.has("ciphertext"));
}

#[test]
fn v04_lost_key_fails_every_call_and_makes_no_new_key() {
    let inst = start();
    let mut c = inst.login_admin();
    ok(&vault(&mut c, "set", &set_args("pg", "password", &random_token(), "")));
    let key = inst.data_dir().join("vault.key");
    fs::remove_file(&key).unwrap();
    let before = fs::read(inst.data_dir().join("vault.json")).unwrap();
    for (cmd, args) in [
        ("list", "{}".to_string()),
        ("set", set_args("other", "token", &random_token(), "")),
        ("delete", r#"{"name":"pg","force":true}"#.to_string()),
    ] {
        let m = err(&vault(&mut c, cmd, &args));
        assert!(m.contains("vault.key") && m.contains("won't make a new key"), "{}: {}", cmd, m);
    }
    assert!(!key.exists(), "a new key was made");
    assert_eq!(fs::read(inst.data_dir().join("vault.json")).unwrap(), before, "the vault changed");
}

#[test]
fn v05_names_and_values_are_checked() {
    let inst = start();
    let mut c = inst.login_admin();
    let value = random_token();
    for bad in ["", "Upper", "with-dash", "with space", "../up", "a.b", &"a".repeat(49)] {
        let r = vault(&mut c, "set", &set_args(bad, "token", &value, ""));
        let m = err(&r);
        assert!(m.contains("1 to 48 lowercase"), "{:?}: {}", bad, m);
        assert!(!r.0.text().contains(&value));
    }
    ok(&vault(&mut c, "set", &set_args(&"a".repeat(48), "token", &value, "")));
    let m = err(&vault(&mut c, "set", &set_args("short", "token", "abc", "")));
    assert!(m.contains("at least 4 bytes"), "{}", m);
    let m = err(&vault(&mut c, "set", &set_args("big", "token", &"x".repeat(64 * 1024 + 1), "")));
    assert!(m.contains("64 KB"), "{}", m);
    let m = err(&vault(&mut c, "set", &set_args("kindy", "magic", &value, "")));
    assert!(m.contains("token, password, header, oauth, other"), "{}", m);
    // a bad name never reaches the file
    let v = fs::read_to_string(inst.data_dir().join("vault.json")).unwrap();
    assert!(!v.contains("Upper") && !v.contains("short"));
}

#[test]
fn v06_delete_refuses_a_secret_in_use_unless_forced() {
    let inst = start();
    let mut c = inst.login_admin();
    ok(&vault(&mut c, "set", &set_args("pg", "password", &random_token(), "")));
    ok(&vault(&mut c, "set", &set_args("spare", "token", &random_token(), "")));
    let auto = r#"{"name":"Nightly backup","steps":[
      {"id":"s1","name":"Ping","kind":"command","params":{"lib":"app","ctl":"app","cmd":"deviceid","params":{"x":"{{secret:pg}}"}}}]}"#;
    let r = c.call("automations", "save", &[("automation", auto), ("regenerate_token", "false")]);
    assert_eq!(r.json().get_string("status"), "ok", "{}", r.text());

    let j = ok(&vault(&mut c, "used_by", r#"{"name":"pg"}"#));
    assert!(j.get_boolean("exists"));
    let u = j.get_array("used_by");
    assert_eq!(u.len(), 1);
    assert_eq!(u.get_object(0).get_string("name"), "Nightly backup");
    assert_eq!(u.get_object(0).get_string("step"), "s1");

    let j = ok(&vault(&mut c, "list", "{}"));
    let e = j.get_array("entries");
    let pg = (0..e.len()).map(|i| e.get_object(i)).find(|o| o.get_string("name") == "pg").unwrap();
    assert_eq!(pg.get_array("used_by").len(), 1);

    let r = vault(&mut c, "delete", r#"{"name":"pg","force":false}"#);
    let m = err(&r);
    assert!(m.contains("Nightly backup") && m.contains("force"), "{}", m);
    assert_eq!(r.1.get_array("used_by").len(), 1);
    ok(&vault(&mut c, "delete", r#"{"name":"spare","force":false}"#));
    let j = ok(&vault(&mut c, "delete", r#"{"name":"pg","force":true}"#));
    assert!(j.get_boolean("deleted"));
    let j = ok(&vault(&mut c, "list", "{}"));
    assert_eq!(j.get_array("entries").len(), 0);
    let m = err(&vault(&mut c, "delete", r#"{"name":"pg","force":true}"#));
    assert!(m.contains("no secret named pg"), "{}", m);
}

#[test]
fn v07_only_admins() {
    let inst = start();
    let mut admin = inst.login_admin();
    ok(&vault(&mut admin, "set", &set_args("pg", "password", &random_token(), "")));
    let calls: [(&str, String); 5] = [
        ("list", "{}".to_string()),
        ("set", set_args("x_name", "token", &random_token(), "")),
        ("delete", r#"{"name":"pg","force":true}"#.to_string()),
        ("used_by", r#"{"name":"pg"}"#.to_string()),
        ("test_vault", "{}".to_string()),
    ];
    for who in ["user", "anonymous"] {
        let mut c = if who == "user" { inst.login_user() } else { inst.client() };
        for (cmd, args) in calls.iter() {
            let r = c.exec_cmd("automations", "vault", cmd, args);
            let t = r.text();
            assert!(t.contains("UNAUTHORIZED") || r.status == 401 || r.status == 403, "{} ran {}: {}", who, cmd, t);
            assert!(!t.contains("\"status\":\"ok\""), "{} ran {}: {}", who, cmd, t);
        }
    }
    // nothing changed
    let j = ok(&vault(&mut admin, "list", "{}"));
    assert_eq!(j.get_array("entries").len(), 1);
}
