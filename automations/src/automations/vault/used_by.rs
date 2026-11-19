use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::vault::core::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["name"] {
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
        used_by(arg_0)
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

pub fn used_by(name: String) -> DataObject {
let name = name.trim().to_string();
if !valid_name(&name) {
    return reply_err(NAME_RULE);
}
let uses = usage();
let mut o = DataObject::new();
o.put_string("name", &name);
o.put_boolean("exists", exists_in(&root(), &name));
o.put_array("used_by", uses_array(uses.get(&name)));
flat_ok(o)

}
