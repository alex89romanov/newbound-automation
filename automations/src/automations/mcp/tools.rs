use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::Value;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["server", "refresh"] {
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
        let arg_0: String = o.get_string("server");
        let arg_1: Data = o.get_property("refresh");
        tools(arg_0, arg_1)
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

pub fn tools(server: String, refresh: Data) -> DataObject {
let def = match server_def(&server) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let (list, cached) = match crate::automations::mcp::client::tools(&def, flag(&refresh)) {
    Ok(x) => x,
    Err(e) => return mcp_reply_err(&e),
};
let mut o = DataObject::new();
o.put_string("server", &server);
o.put_boolean("cached", cached);
put_json(&mut o, "tools", &Value::Array(list));
flat_ok(o)

}
