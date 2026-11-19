// Starts a run (the entry timers, events, webhooks and run_now use).
let kind = match &trigger_kind {
    Data::DString(s) if !s.is_empty() => s.clone(),
    _ => "manual".to_string(),
};
let mut trigger = DataObject::new();
trigger.put_string("kind", &kind);
match &trigger_data {
    Data::DObject(r) => trigger.put_object("data", DataObject::get(*r).deep_copy()),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => trigger.put_object("data", o),
        Err(_) => return reply_err("trigger_data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => trigger.put_object("data", DataObject::new()),
    _ => return reply_err("trigger_data must be a JSON object."),
}
let who = match &by {
    Data::DString(s) if !s.is_empty() => s.clone(),
    _ => session_user(&nn_sessionid),
};
match start_run(&automation, trigger, &who, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}
