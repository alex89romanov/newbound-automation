use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::Value;

/// http://127.0.0.1:<http_port> from config.properties, for callers that
/// don't say which address the browser uses.
fn default_origin() -> String {
    let globals = flowlang::datastore::DataStore::globals();
    let mut port = "0".to_string();
    if globals.has("system") && globals.get_object("system").has("config") {
        let c = globals.get_object("system").get_object("config");
        port = c.try_get_string("http_port").ok().or_else(|| c.try_get_int("http_port").ok().map(|i| i.to_string())).unwrap_or(port);
    }
    format!("http://127.0.0.1:{}", port)
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["server", "origin", "nn_sessionid"] {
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
        let arg_1: Data = o.get_property("origin");
        let arg_2: String = o.get_string("nn_sessionid");
        oauth_start(arg_0, arg_1, arg_2)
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

pub fn oauth_start(server: String, origin: Data, nn_sessionid: String) -> DataObject {
let def = match server_def(&server) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let origin_s = match &origin {
    Data::DString(s) if !s.trim().is_empty() => s.trim().to_string(),
    _ => default_origin(),
};
let by = session_user(&nn_sessionid);
match crate::automations::mcp::client::oauth_start(&def, &origin_s, &nn_sessionid, &by) {
    Ok(v) => {
        let mut o = DataObject::new();
        o.put_string("server", &server);
        if let Value::Object(m) = v {
            for (k, x) in m.iter() {
                put_json(&mut o, k, x);
            }
        }
        o.put_string("note", "Open the address in a new tab and sign in there. The sign-in service sends your browser back to the redirect address, so it must be reachable from this browser.");
        flat_ok(o)
    }
    Err(e) => reply_err(&e),
}

}
