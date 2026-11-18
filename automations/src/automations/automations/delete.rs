use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["id", "delete_runs"] {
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
        let arg_1: Data = o.get_property("delete_runs");
        delete(arg_0, arg_1)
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

pub fn delete(id: String, delete_runs: Data) -> DataObject {
let p = match automation_path(&id) {
    Ok(p) => p,
    Err(e) => return reply_err(&e),
};
if !p.is_file() {
    return reply_err(&format!("There is no automation with id {}.", id));
}
crate::automations::engine::arm::disarm_automation(&id);
if let Err(e) = std::fs::remove_file(&p) {
    return reply_err(&format!("Could not delete the automation: {}", e));
}
let mut runs_deleted = false;
if flag(&delete_runs) {
    match runs_path(&id) {
        Ok(rp) => {
            if rp.is_dir() {
                if let Err(e) = std::fs::remove_dir_all(&rp) {
                    return reply_err(&format!("The automation is deleted, but its run history could not be: {}", e));
                }
            }
            runs_deleted = true;
        }
        Err(e) => return reply_err(&e),
    }
}
let mut o = DataObject::new();
o.put_string("id", &id);
o.put_boolean("runs_deleted", runs_deleted);
reply_obj(o)

}
