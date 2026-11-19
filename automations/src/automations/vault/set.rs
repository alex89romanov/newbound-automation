use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::vault::core::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["name", "kind", "value", "note", "nn_sessionid"] {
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
        let arg_0: String = o.get_string("name");
        let arg_1: String = o.get_string("kind");
        let arg_2: String = o.get_string("value");
        let arg_3: Data = o.get_property("note");
        let arg_4: String = o.get_string("nn_sessionid");
        set(arg_0, arg_1, arg_2, arg_3, arg_4)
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

pub fn set(name: String, kind: String, value: String, note: Data, nn_sessionid: String) -> DataObject {
let note_s = match &note {
    Data::DString(s) => s.clone(),
    _ => String::new(),
};
let by = session_user(&nn_sessionid);
let res = {
    let _g = lock();
    match root_dir() {
        Ok(d) => set_in(&d, &os_keychain(), &wanted_store(), name.trim(), kind.trim(), &value, &note_s, &by),
        Err(e) => Err(e),
    }
};
wipe(value);
match res {
    Ok(o) => flat_ok(o),
    Err(e) => reply_err(&e),
}

}
