use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::start_run;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["id", "data", "nn_sessionid"] {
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
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("data");
        let arg_2: String = o.get_string("nn_sessionid");
        run_now(arg_0, arg_1, arg_2)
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

pub fn run_now(id: String, data: Data, nn_sessionid: String) -> DataObject {
// Runs an automation now, whatever its trigger (trigger.kind = manual).
let d = match &data {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => DataObject::new(),
    _ => return reply_err("data must be a JSON object."),
};
let mut t = DataObject::new();
t.put_string("kind", "manual");
t.put_object("data", d);
let mut by = session_user(&nn_sessionid);
if by.is_empty() {
    by = "admin".to_string();
}
match start_run(&id, t, &by, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
