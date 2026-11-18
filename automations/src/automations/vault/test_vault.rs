use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::vault::core::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_vault()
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

pub fn test_vault() -> DataObject {
let mut checks = DataArray::new();
let mut all_ok = true;
for (name, ok) in self_checks() {
    all_ok &= ok;
    let mut c = DataObject::new();
    c.put_string("check", &name);
    c.put_string("level", if ok { "ok" } else { "fail" });
    checks.push_object(c);
}
let mut o = DataObject::new();
o.put_boolean("all_ok", all_ok);
o.put_array("checks", checks);
flat_ok(o)

}
