use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::engine::files::*;
use crate::automations::automations::save::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        test_records()
    })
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
