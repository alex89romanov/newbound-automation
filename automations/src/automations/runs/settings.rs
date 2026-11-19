use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["keep_runs"] {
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
        let arg_0: Data = o.get_property("keep_runs");
        settings(arg_0)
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

pub fn settings(keep_runs: Data) -> DataObject {
// keep_runs null = read; a number 1-10000 = set.
let mut s = crate::automations::engine::files::settings();
match &keep_runs {
    Data::DNull => {}
    d => {
        let n = match d {
            Data::DInt(i) => *i,
            Data::DFloat(f) => *f as i64,
            Data::DString(t) => match t.trim().parse::<i64>() { Ok(n) => n, Err(_) => return reply_err("keep_runs must be a whole number.") },
            _ => return reply_err("keep_runs must be a whole number."),
        };
        if !(1..=10000).contains(&n) {
            return reply_err("keep_runs must be between 1 and 10000.");
        }
        s.put_int("keep_runs", n);
        if let Err(e) = store_settings(&s) {
            return reply_err(&e);
        }
    }
}
reply_obj(s)

}
