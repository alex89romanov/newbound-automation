use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::start_run;

/// The trigger a test run starts with: the automation's trigger kind, and
/// the sample placed where a real trigger of that kind puts its data.
pub fn test_trigger(rec_trigger: &DataObject, sample: &DataObject) -> DataObject {
    let kind = rec_trigger.try_get_string("kind").unwrap_or_else(|_| "manual".to_string());
    let mut t = DataObject::new();
    t.put_string("kind", &kind);
    t.put_boolean("test", true);
    match kind.as_str() {
        "webhook" => {
            t.put_string("method", &sample.try_get_string("method").unwrap_or_else(|_| "POST".to_string()));
            for k in ["body", "query", "headers"] {
                if sample.has(k) {
                    t.set_property(k, sample.get_property(k));
                } else if k == "body" {
                    t.put_null("body");
                } else {
                    t.put_object(k, DataObject::new());
                }
            }
            t.put_object("data", DataObject::new());
        }
        "event" => {
            t.put_string("app", &rec_trigger.try_get_string("app").unwrap_or_default());
            t.put_string("event", &rec_trigger.try_get_string("event").unwrap_or_default());
            t.put_object("data", sample.deep_copy());
        }
        _ => t.put_object("data", sample.deep_copy()),
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    #[test]
    fn webhook_sample_lands_where_a_real_call_puts_it() {
        init();
        let rt = DataObject::from_string(r#"{"kind":"webhook"}"#);
        let s = DataObject::from_string(r#"{"body":{"text":"hi"},"query":{"a":"1"}}"#);
        let t = test_trigger(&rt, &s);
        assert_eq!(t.get_string("kind"), "webhook");
        assert_eq!(t.get_object("body").get_string("text"), "hi");
        assert_eq!(t.get_object("query").get_string("a"), "1");
        assert_eq!(t.get_string("method"), "POST");
        assert!(t.get_boolean("test"));
    }
    #[test]
    fn event_sample_is_the_event_data() {
        init();
        let rt = DataObject::from_string(r#"{"kind":"event","app":"camera","event":"motion_begin"}"#);
        let s = DataObject::from_string(r#"{"zone":"garage"}"#);
        let t = test_trigger(&rt, &s);
        assert_eq!(t.get_string("app"), "camera");
        assert_eq!(t.get_object("data").get_string("zone"), "garage");
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["id", "sample", "nn_sessionid"] {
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
        let arg_1: Data = o.get_property("sample");
        let arg_2: String = o.get_string("nn_sessionid");
        test_run(arg_0, arg_1, arg_2)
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

pub fn test_run(id: String, sample: Data, nn_sessionid: String) -> DataObject {
let rec = match load_automation(&id) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
let s = match &sample {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(x) if !x.trim().is_empty() => match DataObject::try_from_string(x) {
        Ok(o) => o,
        Err(_) => return reply_err("The sample trigger data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => DataObject::new(),
    _ => return reply_err("The sample trigger data must be a JSON object."),
};
let rt = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
let t = test_trigger(&rt, &s);
let mut by = session_user(&nn_sessionid);
if by.is_empty() {
    by = "admin".to_string();
}
match start_run(&id, t, &by, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
