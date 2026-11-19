use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::check::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_templates()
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

pub fn test_templates() -> DataObject {
// Exercises the template, truthiness, redaction and validation functions.
let mut checks = DataArray::new();
let ctx = DataObject::from_string(r#"{"trigger":{"body":{"n":7,"who":"Ada"}},"steps":{"s1":{"ok":true,"ms":12,"error":null,"output":{"items":[{"name":"first"}]}}},"run":{"id":"r1"},"automation":{"name":"Nightly","id":"a1"}}"#);
let none = |n: &str| -> Result<String, String> { if n == "pg" { Ok("hunter22".into()) } else { Err(format!("no secret {}", n)) } };
let r = |s: &str| resolve(&Data::DString(s.to_string()), &ctx, &none).map(|v| { let mut h = DataObject::new(); h.set_property("v", v.data()); h });
match r("{{steps.s1.output.items.0.name}}") {
    Ok(h) => check_item(&mut checks, "nested path and array index", h.get_string("v") == "first", &h.get_string("v")),
    Err(e) => check_item(&mut checks, "nested path and array index", false, &e),
}
match r("{{steps.s1.ms}}") {
    Ok(h) => check_item(&mut checks, "a whole-string template keeps its type", h.get_property("v").is_int(), "steps.s1.ms is a number"),
    Err(e) => check_item(&mut checks, "a whole-string template keeps its type", false, &e),
}
match r("took {{steps.s1.ms}} ms, pw {{secret:pg}}") {
    Ok(h) => check_item(&mut checks, "embedded templates are text", h.get_string("v") == "took 12 ms, pw hunter22", &redact(&h.get_string("v"), &[("pg".into(), "hunter22".into())])),
    Err(e) => check_item(&mut checks, "embedded templates are text", false, &e),
}
match r("{{trigger.body.nope}}") {
    Ok(_) => check_item(&mut checks, "a missing path is an error", false, "it resolved"),
    Err(e) => check_item(&mut checks, "a missing path is an error", e.contains("trigger.body.nope"), &e),
}
let falsy = [Data::DBoolean(false), Data::DInt(0), Data::DNull, Data::DString(String::new()), Data::DString("false".into())];
check_item(&mut checks, "when: false, 0, null, \"\" and \"false\" are false", falsy.iter().all(|d| !truthy(d)) && truthy(&Data::DString("0".into())), "");
let sec = vec![("k".to_string(), "p@ss word".to_string())];
let text = format!("{} {} {}", "p@ss word", b64std(b"p@ss word"), url_encode("p@ss word"));
let out = redact(&text, &sec);
check_item(&mut checks, "redaction: plain, base64, URL-encoded", out.matches("••••(k)").count() == 3, &out);
let view = View { commands: vec!["app.app.deviceid".into()], step_kinds: vec!["command".into(), "condition".into()], peers: None, secrets: Some(vec![]), automations: vec![], allow_seconds: false };
let rec = DataObject::from_string(r#"{"id":"a1","trigger":{"kind":"manual"},"steps":[{"id":"s1","kind":"command","params":{"lib":"app","ctl":"app","cmd":"deviceid","params":{"x":"{{steps.s2.ok}}"}}},{"id":"s2","kind":"condition","when":"true"}]}"#);
let p = validate(&rec, &view, &|_| Ok(()));
check_item(&mut checks, "a forward step reference is refused", p.len() == 1 && p[0].starts_with("Step 1 (s1)"), &p.join(" "));
checks_reply(checks)

}
