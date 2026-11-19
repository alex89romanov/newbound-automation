use ndata::dataobject::DataObject;
use ndata::data::Data;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["code", "state", "error", "iss", "nn_sessionid"] {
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
        let arg_0: Data = o.get_property("code");
        let arg_1: Data = o.get_property("state");
        let arg_2: Data = o.get_property("error");
        let arg_3: Data = o.get_property("iss");
        let arg_4: String = o.get_string("nn_sessionid");
        mcp_oauth_callback(arg_0, arg_1, arg_2, arg_3, arg_4)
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

pub fn mcp_oauth_callback(code: Data, state: Data, error: Data, iss: Data, nn_sessionid: String) -> DataObject {
let text = |d: &Data| match d {
    Data::DString(s) => s.clone(),
    _ => String::new(),
};
let (ok, msg) = crate::automations::mcp::client::oauth_finish(&text(&code), &text(&state), &text(&error), &text(&iss), &nn_sessionid);
crate::automations::mcp::client::oauth_page(ok, &msg)

}
