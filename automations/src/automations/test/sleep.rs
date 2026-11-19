use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["ms"] {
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
        let arg_0: Data = o.get_property("ms");
        sleep(arg_0)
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

pub fn sleep(ms: Data) -> DataObject {
let n = match &ms { Data::DInt(i) => *i, Data::DString(s) => s.parse().unwrap_or(0), _ => 0 }.clamp(0, 600_000);
std::thread::sleep(std::time::Duration::from_millis(n as u64));
let mut o = DataObject::new();
o.put_int("slept", n);
reply_obj(o)

}
