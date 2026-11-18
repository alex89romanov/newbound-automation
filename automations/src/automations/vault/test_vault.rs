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
// The same shape as every in-store test_* command (engine.files helpers):
// {status, all_ok, fails, checks: [{check, level: ok | fail, detail}]}.
let mut checks = DataArray::new();
for (name, ok) in self_checks() {
    crate::automations::engine::files::check_item(&mut checks, &name, ok, "");
}
crate::automations::engine::files::checks_reply(checks)

}
