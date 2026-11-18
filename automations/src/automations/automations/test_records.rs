use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::automations::save::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_records()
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

pub fn test_records() -> DataObject {
// Exercises the record shape and the webhook token.
let mut checks = DataArray::new();
let n = |j: &str| normalize(&DataObject::from_string(j), None, "admin", 1000, false);
match n(r#"{"name":" Nightly ","steps":[{"id":"s1","kind":"command"}]}"#) {
    Ok((r, _)) => check_item(&mut checks, "defaults are filled", r.get_string("name") == "Nightly" && r.get_string("concurrency") == "skip"
        && r.get_array("steps").get_object(0).get_int("timeout_secs") == 300, ""),
    Err(e) => check_item(&mut checks, "defaults are filled", false, &e),
}
for bad in ["../x", "a/b", ""] {
    let e = n(&format!(r#"{{"name":"x","steps":[{{"id":"{}","kind":"command"}}]}}"#, bad)).err().unwrap_or_default();
    check_item(&mut checks, &format!("step id {:?} is refused", bad), e.starts_with("Step 1"), &e);
}
let e = n(r#"{"name":"x","steps":[{"id":"s1","kind":"teapot"}]}"#).err().unwrap_or_default();
check_item(&mut checks, "an unknown step kind is named", e.contains("teapot") && e.starts_with("Step 1"), &e);
match n(r#"{"name":"x","trigger":{"kind":"webhook","token_hash":"evil"}}"#) {
    Ok((r, tok)) => check_item(&mut checks, "a webhook hash is never taken from input", tok && !r.get_object("trigger").has("token_hash"), ""),
    Err(e) => check_item(&mut checks, "a webhook hash is never taken from input", false, &e),
}
let t = new_token().unwrap_or_default();
check_item(&mut checks, "tokens are 32 random bytes, base64url", t.len() == 43 && t != new_token().unwrap_or_default(), "");
check_item(&mut checks, "SHA-256", sha256_hex("abc") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", "");
checks_reply(checks)

}
