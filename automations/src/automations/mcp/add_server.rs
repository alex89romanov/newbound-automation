use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::{json, Value};

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["server", "nn_sessionid"] {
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
        let arg_0: Data = o.get_property("server");
        let arg_1: String = o.get_string("nn_sessionid");
        add_server(arg_0, arg_1)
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

pub fn add_server(server: Data, nn_sessionid: String) -> DataObject {
let input = match json_param(&server) {
    Ok(Value::Object(m)) => Value::Object(m),
    Ok(_) => return reply_err("server must be a JSON object."),
    Err(e) => return reply_err(&e),
};
let by = session_user(&nn_sessionid);
let _g = defs_lock();
let mut all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
let given = input.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
let (id, old) = if given.is_empty() {
    (new_id(), None)
} else {
    if !valid_id(&given) || !all.has(&given) {
        return reply_err(&format!("There is no MCP server with id {}.", given));
    }
    (given.clone(), Some(all.get_object(&given).to_json()))
};
let root = root();
let has = |n: &str| crate::automations::vault::core::exists_in(&root, n);
let rec = match normalize_server(&id, &input, old.as_ref(), &by, &has) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
let mut holder = DataObject::new();
put_json(&mut holder, "r", &rec);
all.put_object(&id, holder.get_object("r"));
if let Err(e) = save_servers(&all) {
    return reply_err(&e);
}
let def = ServerDef::from_record(&id, &all.get_object(&id));
if old.is_some() && (!def.enabled) {
    stop(&id);
}
let mut v = rec.clone();
v["id"] = json!(id);
let mut o = DataObject::new();
o.put_string("id", &id);
o.put_boolean("replaced", old.is_some());
put_json(&mut o, "server", &v);
if def.transport == "stdio" {
    o.put_string("warning", STDIO_WARNING);
}
flat_ok(o)

}
