//! The library boots inside a disposable instance and answers its admin.

mod common;
use common::*;

#[test]
fn an_instance_boots_with_the_library_and_lists_no_automations() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let r = admin.get("/automations/list");
    assert_eq!(r.status, 200, "{}\n--- log ---\n{}", r.text(), inst.log());
    let j = r.json();
    assert_eq!(j.get_string("status"), "ok", "{}", r.text());
    assert_eq!(j.get_array("data").len(), 0, "{}", r.text());
}

#[test]
fn anonymous_is_refused() {
    let inst = Instance::start();
    let r = inst.client().get("/automations/list");
    let j = r.json();
    assert_eq!(j.get_string("status"), "err", "{}", r.text());
    assert!(j.get_string("msg").starts_with("UNAUTHORIZED"), "{}", r.text());
    assert!(!j.has("data"), "{}", r.text());
}

#[test]
fn the_app_page_is_served() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    let r = admin.get("/automations/index.html");
    assert_eq!(r.status, 200);
    let t = r.text();
    assert!(t.contains("\"lib\":\"automations\""), "{}", t);
    // On the kit the page names who may use it with "needs" (app.ui sends
    // anyone signed out to sign in and shows No access to the rest); the
    // server still checks every command (anonymous_is_refused).
    assert!(t.contains("\"needs\": [\"admin\"]"), "{}", t);
    let icon = admin.get("/app/asset/automations/icons/automations.svg");
    assert_eq!(icon.status, 200);
    assert!(icon.text().starts_with("<svg"), "{}", icon.text());
}
