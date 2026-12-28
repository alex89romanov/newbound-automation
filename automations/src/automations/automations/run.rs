use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::start_run;

/// What a JSON-object parameter was given: None for null or "", the object,
/// or the error to answer.
pub fn object_param(d: &Data, what: &str) -> Result<Option<DataObject>, String> {
    match d {
        Data::DObject(r) => Ok(Some(DataObject::get(*r).deep_copy())),
        // Only a JSON object: ndata's parser panics on other JSON ("[1]").
        Data::DString(s) if !s.trim().is_empty() => {
            if !s.trim_start().starts_with('{') {
                return Err(format!("{} must be a JSON object.", what));
            }
            DataObject::try_from_string(s)
                .map(Some)
                .map_err(|_| format!("{} must be a JSON object.", what))
        }
        Data::DNull | Data::DString(_) => Ok(None),
        _ => Err(format!("{} must be a JSON object.", what)),
    }
}

/// The trigger a Run starts with. `manual_shape` (only the old run_now
/// alias) gives kind "manual" with the example as trigger.data, whatever the
/// automation's trigger. Otherwise the trigger is the automation's own kind,
/// and the example goes where a real trigger of that kind puts its data:
/// method, body, query, headers for a webhook; trigger.data for the rest.
pub fn button_trigger(rec_trigger: &DataObject, example: Option<&DataObject>, manual_shape: bool) -> DataObject {
    let kind = if manual_shape { "manual".to_string() } else { rec_trigger.try_get_string("kind").unwrap_or_else(|_| "manual".to_string()) };
    let empty = DataObject::new();
    let ex = example.unwrap_or(&empty);
    let mut t = DataObject::new();
    t.put_string("kind", &kind);
    t.put_boolean("by_button", true);
    if example.is_some() {
        t.put_boolean("example", true);
    }
    match kind.as_str() {
        "webhook" => {
            t.put_string("method", &ex.try_get_string("method").unwrap_or_else(|_| "POST".to_string()));
            for k in ["body", "query", "headers"] {
                if ex.has(k) {
                    t.set_property(k, ex.get_property(k));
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
            t.put_object("data", ex.deep_copy());
        }
        _ => t.put_object("data", ex.deep_copy()),
    }
    t
}

/// Starts a run the way the Run button does. `by` is the caller's login id
/// ("" when the session can't be found: nobody is guessed).
pub fn start_button_run(id: &str, example: Option<DataObject>, until: &Data, watching: bool, manual_shape: bool, nn_sessionid: &str) -> DataObject {
    let rec = match load_automation(id) {
        Ok(r) => r,
        Err(e) => return reply_err(&e),
    };
    let rt = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
    let mut t = button_trigger(&rt, example.as_ref(), manual_shape);
    if let Data::DString(u) = until {
        let u = u.trim();
        if !u.is_empty() {
            let known = rec.try_get_array("steps").map(|a| a.objects().iter().any(|x| x.object().try_get_string("id").unwrap_or_default() == u)).unwrap_or(false);
            if !known {
                return reply_err(&format!("This automation has no step {}. Save it first, then try again.", u));
            }
            t.put_string("until", u);
        }
    }
    if watching {
        t.put_boolean("watching", true);
    }
    let by = session_user(nn_sessionid);
    match start_run(id, t, &by, None, 0) {
        Ok(r) => reply_obj(r),
        Err(e) => reply_err(&e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    #[test]
    fn a_webhook_example_lands_where_a_real_call_puts_it() {
        init();
        let rt = DataObject::from_string(r#"{"kind":"webhook"}"#);
        let s = DataObject::from_string(r#"{"body":{"text":"hi"},"query":{"a":"1"}}"#);
        let t = button_trigger(&rt, Some(&s), false);
        assert_eq!(t.get_string("kind"), "webhook");
        assert_eq!(t.get_object("body").get_string("text"), "hi");
        assert_eq!(t.get_object("query").get_string("a"), "1");
        assert_eq!(t.get_string("method"), "POST");
        assert!(t.get_boolean("by_button") && t.get_boolean("example"));
        assert!(!t.has("test"));
    }
    #[test]
    fn an_event_example_is_the_event_data() {
        init();
        let rt = DataObject::from_string(r#"{"kind":"event","app":"camera","event":"motion_begin"}"#);
        let s = DataObject::from_string(r#"{"zone":"garage"}"#);
        let t = button_trigger(&rt, Some(&s), false);
        assert_eq!(t.get_string("app"), "camera");
        assert_eq!(t.get_object("data").get_string("zone"), "garage");
    }
    #[test]
    fn no_example_is_not_an_example() {
        init();
        let rt = DataObject::from_string(r#"{"kind":"webhook"}"#);
        let t = button_trigger(&rt, None, false);
        assert!(t.get_boolean("by_button") && !t.has("example"));
        assert!(t.get_property("body").is_null());
        let m = button_trigger(&rt, None, true);
        assert_eq!(m.get_string("kind"), "manual");
        assert_eq!(m.get_object("data").to_string(), "{}");
    }
    #[test]
    fn object_params_are_checked() {
        init();
        assert!(object_param(&Data::DNull, "example").unwrap().is_none());
        assert!(object_param(&Data::DString(" ".into()), "example").unwrap().is_none());
        assert_eq!(object_param(&Data::DString(r#"{"a":1}"#.into()), "example").unwrap().unwrap().get_int("a"), 1);
        assert_eq!(object_param(&Data::DString("[1]".into()), "The example").unwrap_err(), "The example must be a JSON object.");
        assert_eq!(object_param(&Data::DString("{nope".into()), "The example").unwrap_err(), "The example must be a JSON object.");
        assert_eq!(object_param(&Data::DString("7".into()), "data").unwrap_err(), "data must be a JSON object.");
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id", "example", "until", "watching", "nn_sessionid"], || {
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("example");
        let arg_2: Data = o.get_property("until");
        let arg_3: Data = o.get_property("watching");
        let arg_4: String = o.get_string("nn_sessionid");
        run(arg_0, arg_1, arg_2, arg_3, arg_4)
    })
}

pub fn run(id: String, example: Data, until: Data, watching: Data, nn_sessionid: String) -> DataObject {
// The Run button (AUT-1 D6): one command for the editor, the list and Run up to here.
let ex = match object_param(&example, "The example") {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
start_button_run(&id, ex, &until, flag(&watching), false, &nn_sessionid)

}
