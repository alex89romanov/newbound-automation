use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::run::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["run", "nn_sessionid"] {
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
        let arg_0: String = o.get_string("run");
        let arg_1: String = o.get_string("nn_sessionid");
        retry(arg_0, arg_1)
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

pub fn retry(run: String, nn_sessionid: String) -> DataObject {
// A new run with the same trigger, started by the caller, linked by retry_of.
let (aid, old) = match find_run(&run) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
let mut by = session_user(&nn_sessionid);
if by.is_empty() {
    by = "admin".to_string();
}
let trigger = old.try_get_object("trigger").map(|t| t.deep_copy()).unwrap_or_else(|_| DataObject::new());
let mut trigger = trigger;
trigger.put_int("at", now_ms());
match start_run(&aid, trigger, &by, Some(&run), 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
