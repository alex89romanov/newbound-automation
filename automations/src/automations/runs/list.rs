use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::*;

fn opt_int(d: &Data) -> Option<i64> {
    match d {
        Data::DInt(i) => Some(*i),
        Data::DFloat(f) => Some(*f as i64),
        Data::DString(s) => s.trim().parse().ok(),
        _ => None,
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["automation", "status", "limit", "before"] {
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
        let arg_0: Data = o.get_property("automation");
        let arg_1: Data = o.get_property("status");
        let arg_2: Data = o.get_property("limit");
        let arg_3: Data = o.get_property("before");
        list(arg_0, arg_1, arg_2, arg_3)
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

pub fn list(automation: Data, status: Data, limit: Data, before: Data) -> DataObject {
// Newest first. automation empty/null = every automation; status filters;
// before (ms) pages: only runs that started earlier.
let aid = match &automation { Data::DString(s) => s.clone(), _ => String::new() };
let want = match &status { Data::DString(s) => s.clone(), _ => String::new() };
let limit = opt_int(&limit).unwrap_or(50).clamp(1, 500) as usize;
let before = opt_int(&before);
let owners = if aid.is_empty() {
    run_owners()
} else {
    if !valid_id(&aid) {
        return reply_err(&format!("'{}' is not a valid automation id.", aid));
    }
    vec![aid.clone()]
};
let mut all: Vec<DataObject> = Vec::new();
for a in owners {
    for r in runs_of(&a) {
        let st = r.try_get_string("status").unwrap_or_default();
        if !want.is_empty() && st != want {
            continue;
        }
        if let Some(b) = before {
            if r.try_get_int("started").unwrap_or(0) >= b {
                continue;
            }
        }
        all.push(r);
    }
}
all.sort_by(|a, b| b.try_get_int("started").unwrap_or(0).cmp(&a.try_get_int("started").unwrap_or(0)));
let more = all.len() > limit;
let mut rows = DataArray::new();
let mut last = None;
for r in all.iter().take(limit) {
    rows.push_object(run_summary(r));
    last = r.try_get_int("started").ok();
}
let mut o = reply_list(rows);
match (more, last) {
    (true, Some(t)) => o.put_int("next_before", t),
    _ => o.put_null("next_before"),
}
o

}
