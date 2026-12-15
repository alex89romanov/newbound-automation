use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::actions::browse::{list_folder, places};
use crate::automations::actions::disks::{disks_reply, disk_list};
use crate::automations::actions::check_site::site_reply;
use crate::automations::actions::zip::zip_folder;

struct Checks {
    list: DataArray,
}

impl Checks {
    fn add(&mut self, name: &str, ok: bool, detail: &str) {
        crate::automations::engine::files::check_item(&mut self.list, name, ok, detail);
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        test_actions()
    })
}

pub fn test_actions() -> DataObject {
let mut c = Checks { list: DataArray::new() };
let d = std::env::temp_dir().join(format!("au-actions-{}-{}", std::process::id(), crate::automations::engine::files::now_ms()));
let _ = std::fs::create_dir_all(d.join("src/inner"));
let _ = std::fs::write(d.join("src/b.txt"), b"two");
let _ = std::fs::write(d.join("src/inner/a.txt"), b"one");

match list_folder(&d.join("src"), 500) {
    Ok(o) => c.add("browse: folders first, then files", o.get_array("folders").len() == 1 && o.get_array("files").len() == 1, &o.to_string()),
    Err(e) => c.add("browse: folders first, then files", false, &e),
}
c.add("browse: a missing folder is a sentence", list_folder(&d.join("nope"), 5).map(|_| false).unwrap_or_else(|e| e.contains("doesn't exist")), "");
c.add("browse: there are places to start", !places().is_empty(), "");

let g = 1024u64 * 1024 * 1024;
let o = disks_reply(&[("a".to_string(), "/".to_string(), 10 * g, g / 2)], 90.0);
c.add("disks: over the limit both ways", o.get_boolean("any_over") && !o.get_boolean("none_over"), &o.to_string());
match disk_list() {
    Ok(l) => c.add("disks: this machine reports at least one", !l.is_empty() && l.iter().all(|x| x.3 <= x.2), &format!("{} disks", l.len())),
    Err(e) => c.add("disks: this machine reports at least one", false, &e),
}

let s = site_reply(&DataObject::from_string(r#"{"ok":false,"http_status":500,"ms":3}"#));
c.add("site: a 500 is down", s.get_boolean("down") && !s.get_boolean("up"), &s.to_string());
let s = site_reply(&DataObject::from_string(r#"{"ok":true,"http_status":204,"ms":3}"#));
c.add("site: a 204 is up", s.get_boolean("up") && !s.get_boolean("down"), &s.to_string());

match zip_folder(&d.join("src"), &d.join("out.zip")) {
    Ok((files, _)) => c.add("zip: every file", files == 2, &format!("{} files", files)),
    Err(e) => c.add("zip: every file", false, &e),
}
c.add("zip: never overwrites", zip_folder(&d.join("src"), &d.join("out.zip")).is_err(), "");

let _ = std::fs::remove_dir_all(&d);
crate::automations::engine::files::checks_reply(c.list)

}
