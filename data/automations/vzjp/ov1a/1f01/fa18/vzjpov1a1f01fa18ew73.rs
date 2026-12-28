// Starts a run (the entry timers, events, webhooks and run_now use).
let kind = match &trigger_kind {
    Data::DString(s) if !s.is_empty() => s.clone(),
    _ => "manual".to_string(),
};
let mut trigger = DataObject::new();
trigger.put_string("kind", &kind);
// object_param refuses JSON that isn't an object ("[1,2]") before ndata's
// parser sees it: the parser panics on it.
match crate::automations::automations::run::object_param(&trigger_data, "trigger_data") {
    Ok(Some(o)) => trigger.put_object("data", o),
    Ok(None) => trigger.put_object("data", DataObject::new()),
    Err(e) => return reply_err(&e),
}
let who = match &by {
    Data::DString(s) if !s.is_empty() => s.clone(),
    _ => session_user(&nn_sessionid),
};
match start_run(&automation, trigger, &who, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}
