use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["automation"] {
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
        prune(arg_0)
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

pub fn prune(automation: Data) -> DataObject {
// Keeps the newest keep_runs runs of each automation (or of one).
let owners = match &automation {
    Data::DString(s) if !s.is_empty() => {
        if !valid_id(s) {
            return reply_err(&format!("'{}' is not a valid automation id.", s));
        }
        vec![s.clone()]
    }
    _ => run_owners(),
};
let mut removed = 0;
for a in owners {
    match prune_runs(&a) {
        Ok(n) => removed += n,
        Err(e) => return reply_err(&e),
    }
}
let mut o = DataObject::new();
o.put_int("removed", removed);
o.put_int("keep_runs", settings().try_get_int("keep_runs").unwrap_or(DEFAULT_KEEP_RUNS));
reply_obj(o)

}
