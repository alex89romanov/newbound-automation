use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::actions::browse::flat_ok;
use crate::automations::http::request::request_with;

/// The answer for one HTTP reply (as the HTTP step gives it).
pub fn site_reply(r: &DataObject) -> DataObject {
    let code = r.try_get_int("http_status").ok();
    let up = r.try_get_boolean("ok").unwrap_or(false) && code.map(|c| c < 400).unwrap_or(false);
    let mut o = DataObject::new();
    o.put_boolean("up", up);
    o.put_boolean("down", !up);
    match code { Some(c) => o.put_int("http_status", c), None => o.put_null("http_status") }
    o.put_int("ms", r.try_get_int("ms").unwrap_or(0));
    match r.try_get_string("error") {
        Ok(e) if !e.is_empty() => o.put_string("error", &e),
        _ => o.put_null("error"),
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    #[test]
    fn up_and_down() {
        init();
        let up = site_reply(&DataObject::from_string(r#"{"ok":true,"http_status":200,"ms":12}"#));
        assert!(up.get_boolean("up") && !up.get_boolean("down"));
        let err = site_reply(&DataObject::from_string(r#"{"ok":false,"http_status":503,"ms":5}"#));
        assert!(err.get_boolean("down") && err.get_int("http_status") == 503);
        let none = site_reply(&DataObject::from_string(r#"{"ok":false,"ms":5,"error":"Couldn't reach it."}"#));
        assert!(none.get_boolean("down") && none.get_property("http_status").is_null());
        assert_eq!(none.get_string("error"), "Couldn't reach it.");
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["url", "timeout_secs"], || {
        let arg_0: String = o.get_string("url");
        let arg_1: Data = o.get_property("timeout_secs");
        check_site(arg_0, arg_1)
    })
}

pub fn check_site(url: String, timeout_secs: Data) -> DataObject {
let u = url.trim().to_string();
if u.is_empty() {
    return reply_err("Give the web address to check.");
}
let t = match &timeout_secs {
    Data::DNull => Data::DInt(10),
    d => d.clone(),
};
let r = request_with("GET", &u, &Data::DNull, &Data::DNull, &Data::DNull, &Data::DNull, &Data::DNull,
                     &t, &Data::DBoolean(true), &Data::DNull, &Data::DNull);
if r.try_get_string("status").unwrap_or_default() == "err" {
    return reply_err(&r.try_get_string("msg").unwrap_or_else(|_| "That web address can't be used.".to_string()));
}
flat_ok(site_reply(&r))

}
