use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::scripts::run::*;

// automations.scripts.cancel (2-SCRIPTS S4): kill a running script step's
// whole process tree. The engine calls cancel_step / cancel_run directly;
// this is the same through a command.

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["run_id", "step_id"] {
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
        let arg_0: String = o.get_string("run_id");
        let arg_1: Data = o.get_property("step_id");
        cancel(arg_0, arg_1)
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

pub fn cancel(run_id: String, step_id: Data) -> DataObject {
if !valid_id(&run_id) {
    return reply_err("run_id must be an id (letters, digits, _ and - only).");
}
let n = match text_param(&step_id) {
    Some(s) if !s.is_empty() => {
        if !valid_id(&s) {
            return reply_err("step_id must be an id (letters, digits, _ and - only).");
        }
        if cancel_step(&run_id, &s) { 1 } else { 0 }
    }
    _ => cancel_run(&run_id),
};
let mut o = DataObject::new();
o.put_string("status", "ok");
o.put_int("cancelled", n as i64);
o

}
