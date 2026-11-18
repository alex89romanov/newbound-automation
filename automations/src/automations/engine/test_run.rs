use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_run()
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

pub fn test_run() -> DataObject {
// Exercises how the executor reads replies and stores output.
let mut checks = DataArray::new();
let o = outcome_of(&DataObject::from_string(r#"{"status":"err","msg":"No."}"#));
check_item(&mut checks, "status err is a failure with its message", !o.ok && o.error.as_deref() == Some("No."), "");
let o = outcome_of(&DataObject::from_string(r#"{"status":"ok","data":{"status":"err","msg":"Peer said no."}}"#));
check_item(&mut checks, "an error inside data is a failure", !o.ok && o.error.as_deref() == Some("Peer said no."), "");
let o = outcome_of(&DataObject::from_string(r#"{"status":"ok","ok":false,"exit_code":2}"#));
check_item(&mut checks, "ok false (script, HTTP, MCP) is a failure", !o.ok && o.error.as_deref() == Some("The script exited with code 2."), "");
let mut big = DataObject::new();
big.put_string("text", &"x".repeat(100_000));
let s = stored_output(&Data::DObject(big.data_ref));
let d = s.data().object();
check_item(&mut checks, "output over 64 KB is cut with a note", d.try_get_boolean("truncated").unwrap_or(false) && d.get_string("note").ends_with("bytes more"), &d.get_string("note"));
let r = unwrap_remote(&DataObject::from_string(r#"{"status":"ok","data":{"status":"ok","data":{"status":"ok","msg":"uuid"}}}"#));
check_item(&mut checks, "a remote reply is unwrapped", r.try_get_string("msg").unwrap_or_default() == "uuid", &r.to_string());
checks_reply(checks)

}
