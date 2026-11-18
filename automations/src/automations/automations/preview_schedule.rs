use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::next_fire;

/// The next `count` fire times after `now`, from `anchor` (all UTC ms).
pub fn preview_times(trigger: &DataObject, anchor: i64, now: i64, count: usize) -> Result<Vec<i64>, String> {
    let mut out = Vec::new();
    let mut t = now;
    while out.len() < count {
        match next_fire(trigger, anchor, t, &chrono::Local)? {
            Some(next) => { out.push(next); t = next; }
            None => break,
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    #[test]
    fn every_two_hours_counts_from_the_anchor() {
        init();
        let t = DataObject::from_string(r#"{"kind":"schedule","every":{"n":2,"unit":"hours"}}"#);
        let anchor = 1_000_000_000_000;
        let v = preview_times(&t, anchor, anchor + 1, 3).unwrap();
        assert_eq!(v, vec![anchor + 7_200_000, anchor + 14_400_000, anchor + 21_600_000]);
    }
    #[test]
    fn bad_unit_is_an_error() {
        init();
        let t = DataObject::from_string(r#"{"kind":"schedule","every":{"n":1,"unit":"fortnights"}}"#);
        assert!(preview_times(&t, 0, 1, 3).is_err());
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["trigger", "updated", "count"] {
        if !o.has(p) {
            let mut e = DataObject::new();
            e.put_string("status", "err");
            e.put_string("msg", &format!("missing required parameter: {}", p));
            let mut result_obj = DataObject::new();
            result_obj.put_object("a", e);
            return result_obj;
        }
    }
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        let arg_0: Data = o.get_property("trigger");
        let arg_1: Data = o.get_property("updated");
        let arg_2: Data = o.get_property("count");
        preview_schedule(arg_0, arg_1, arg_2)
    }));
    match ax {
        Ok(ax) => {
            let mut result_obj = DataObject::new();
    result_obj.put_object("a", ax);
            result_obj
        }
        Err(err) => {
            let mut err_obj = DataObject::new();
            err_obj.put_string("status", "err");

            let msg = if let Some(s) = err.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = err.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic occurred".to_string()
            };

            err_obj.put_string("msg", &msg);
            // Wrapped in the same `a` envelope a successful return uses.
            // Unwrapped, callers that unpack the envelope (newbound's
            // format_result, for one) report an opaque 500 — "Not an object:
            // DString(\"err\")" — instead of this message.
            let mut result_obj = DataObject::new();
            result_obj.put_object("a", err_obj);
            result_obj
        }
    }
}

pub fn preview_schedule(trigger: Data, updated: Data, count: Data) -> DataObject {
let trig = match trigger {
    Data::DObject(_) => trigger.object(),
    Data::DString(s) if s.trim_start().starts_with('{') => DataObject::from_string(&s),
    _ => return reply_err("Give the trigger to preview."),
};
if trig.try_get_string("kind").unwrap_or_default() != "schedule" {
    return reply_err("Only a schedule trigger has fire times.");
}
let now = now_ms();
let anchor = match updated {
    Data::DInt(i) if i > 0 => i,
    Data::DFloat(f) if f > 0.0 => f as i64,
    Data::DString(s) => s.trim().parse::<i64>().unwrap_or(now),
    _ => now,
};
let n = match count {
    Data::DInt(i) => i,
    Data::DString(s) => s.trim().parse::<i64>().unwrap_or(3),
    _ => 3,
}.clamp(1, 10) as usize;
match preview_times(&trig, anchor, now, n) {
    Ok(v) => {
        let mut times = DataArray::new();
        for t in v { times.push_int(t); }
        let mut d = DataObject::new();
        d.put_array("times", times);
        reply_obj(d)
    }
    Err(e) => reply_err(&e),
}

}
