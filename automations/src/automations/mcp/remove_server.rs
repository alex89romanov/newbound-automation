use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::{json, Value};

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["id"] {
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
        remove_server(arg_0)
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

pub fn remove_server(id: String) -> DataObject {
let _g = defs_lock();
let mut all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
if !valid_id(&id) || !all.has(&id) {
    return reply_err(&format!("There is no MCP server with id {}.", id));
}
stop(&id);
let was_oauth = ServerDef::from_record(&id, &all.get_object(&id)).auth_kind == "oauth";
all.remove_property(&id);
if let Err(e) = save_servers(&all) {
    return reply_err(&e);
}
if was_oauth {
    oauth_forget(&id);
}
if let Ok(d) = mcp_dir() {
    let _ = std::fs::remove_file(d.join(format!("{}.log", id)));
    let _ = std::fs::remove_file(d.join(format!("{}.log.1", id)));
}
let mut users: Vec<Value> = Vec::new();
for a in all_automations() {
    let v = a.to_json();
    for s in v.get("steps").and_then(|s| s.as_array()).cloned().unwrap_or_default() {
        if s.get("kind").and_then(|k| k.as_str()) == Some("mcp")
            && s.get("params").and_then(|p| p.get("server")).and_then(|x| x.as_str()) == Some(id.as_str()) {
            users.push(json!({"automation": v.get("id"), "name": v.get("name"), "step": s.get("id")}));
        }
    }
}
let mut o = DataObject::new();
o.put_string("id", &id);
o.put_boolean("removed", true);
put_json(&mut o, "used_by", &Value::Array(users));
flat_ok(o)

}
