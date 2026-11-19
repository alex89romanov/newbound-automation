use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::automations::save::summary;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["id", "enabled"] {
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
        let arg_1: Data = o.get_property("enabled");
        set_enabled(arg_0, arg_1)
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

pub fn set_enabled(id: String, enabled: Data) -> DataObject {
let on = match enabled {
    Data::DBoolean(_) | Data::DString(_) | Data::DInt(_) => flag(&enabled),
    _ => return reply_err("Say whether to turn it on: enabled true or false."),
};
let mut r = match load_automation(&id) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
r.put_boolean("enabled", on);
r.put_int("updated", now_ms());
if let Err(e) = store_automation(&r) {
    return reply_err(&e);
}
let mut o = reply_obj(summary(&r));
if let Err(e) = crate::automations::engine::arm::arm_automation(&r) {
    o.put_string("warning", &e);
}
o

}
