use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::{json, Value};

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        servers()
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

pub fn servers() -> DataObject {
let all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
let mut list: Vec<Value> = Vec::new();
for id in all.get_keys() {
    let rec = all.get_object(&id);
    let def = ServerDef::from_record(&id, &rec);
    let mut v = rec.to_json();
    v["id"] = json!(id);
    v["status"] = full_status(&def);
    if def.transport == "stdio" {
        v["log"] = json!(format!("runtime/automations/mcp/{}.log", id));
    }
    list.push(v);
}
list.sort_by_key(|v| v.get("added").and_then(|a| a.as_i64()).unwrap_or(0));
let mut o = DataObject::new();
put_json(&mut o, "servers", &Value::Array(list));
flat_ok(o)

}
