//! Runs every in-store test_* command of this library and requires all_ok.

mod common;
use common::*;

#[test]
fn every_in_store_test_command_passes() {
    let inst = Instance::start();
    let mut admin = inst.login_admin();
    for (ctl, cmd) in [("engine", "test_templates"), ("engine", "test_schedule"), ("engine", "test_run"), ("automations", "test_records"), ("actions", "test_actions")] {
        let r = admin.exec_cmd("automations", ctl, cmd, "{}");
        let j = r.json();
        assert_eq!(j.get_string("status"), "ok", "{}.{}: {}", ctl, cmd, r.text());
        assert!(j.get_boolean("all_ok"), "{}.{}: {}", ctl, cmd, r.text());
        assert!(j.get_array("checks").len() >= 5, "{}.{}: {}", ctl, cmd, r.text());
    }
}
