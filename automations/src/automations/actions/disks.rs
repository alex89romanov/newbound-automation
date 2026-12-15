use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::actions::browse::flat_ok;

/// A number from a param that may be a number, text or empty.
pub fn number_param(d: &Data) -> Option<f64> {
    match d {
        Data::DInt(i) => Some(*i as f64),
        Data::DFloat(f) => Some(*f),
        Data::DString(s) => s.trim().trim_end_matches('%').trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }

/// The disks as (name, mount, total bytes, free bytes), one per mount, no
/// empty or zero-size ones.
pub fn disk_list() -> Result<Vec<(String, String, u64, u64)>, String> {
    let disks = sysinfo::Disks::new_with_refreshed_list().map_err(|e| format!("This machine didn't say how full its disks are ({}).", e))?;
    let mut out: Vec<(String, String, u64, u64)> = Vec::new();
    for d in &disks {
        let total = d.total_space();
        if total == 0 { continue; }
        let mount = d.mount_point().to_string_lossy().to_string();
        if out.iter().any(|x| x.1 == mount) { continue; }
        out.push((d.name().to_string_lossy().to_string(), mount, total, d.available_space()));
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(out)
}

/// The reply for a disk list and a warning level.
pub fn disks_reply(list: &[(String, String, u64, u64)], warn: f64) -> DataObject {
    let gb = 1024.0 * 1024.0 * 1024.0;
    let mut disks = DataArray::new();
    let mut over = DataArray::new();
    for (name, mount, total, free) in list {
        let used = if *total == 0 { 0.0 } else { round1((*total - (*free).min(*total)) as f64 * 100.0 / *total as f64) };
        let mut o = DataObject::new();
        o.put_string("name", if name.is_empty() { mount } else { name });
        o.put_string("mount", mount);
        o.put_float("total_gb", round1(*total as f64 / gb));
        o.put_float("free_gb", round1(*free as f64 / gb));
        o.put_float("used_percent", used);
        disks.push_object(o);
        if used >= warn { over.push_string(mount); }
    }
    let any = over.len() > 0;
    let mut o = DataObject::new();
    o.put_array("disks", disks);
    o.put_array("over", over);
    o.put_boolean("any_over", any);
    o.put_boolean("none_over", !any);
    o.put_float("warn_percent", warn);
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    #[test]
    fn over_and_both_answers() {
        init();
        let g = 1024u64 * 1024 * 1024;
        let l = vec![("sda1".to_string(), "/".to_string(), 100 * g, 5 * g), ("sdb1".to_string(), "/data".to_string(), 100 * g, 50 * g)];
        let o = disks_reply(&l, 90.0);
        assert_eq!(o.get_array("over").len(), 1);
        assert_eq!(o.get_array("over").get_string(0), "/");
        assert!(o.get_boolean("any_over") && !o.get_boolean("none_over"));
        assert_eq!(o.get_array("disks").get_object(0).get_float("used_percent"), 95.0);
        let o = disks_reply(&l, 99.0);
        assert!(!o.get_boolean("any_over") && o.get_boolean("none_over"));
    }
    #[test]
    fn numbers_from_any_param() {
        assert_eq!(number_param(&Data::DString(" 85 % ".to_string())), Some(85.0));
        assert_eq!(number_param(&Data::DInt(70)), Some(70.0));
        assert_eq!(number_param(&Data::DNull), None);
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["warn_percent"], || {
        let arg_0: Data = o.get_property("warn_percent");
        disks(arg_0)
    })
}

pub fn disks(warn_percent: Data) -> DataObject {
let warn = match &warn_percent {
    Data::DNull => 90.0,
    d => match number_param(d) {
        Some(x) if x > 0.0 && x <= 100.0 => x,
        _ => return reply_err("The warning level must be a percentage between 1 and 100."),
    },
};
let list = match disk_list() {
    Ok(l) => l,
    Err(e) => return reply_err(&e),
};
if list.is_empty() {
    return reply_err("This machine didn't report any disks.");
}
flat_ok(disks_reply(&list, warn))

}
