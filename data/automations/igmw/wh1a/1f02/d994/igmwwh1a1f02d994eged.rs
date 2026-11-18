// Runs an automation now, whatever its trigger (trigger.kind = manual).
let d = match &data {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => DataObject::new(),
    _ => return reply_err("data must be a JSON object."),
};
let mut t = DataObject::new();
t.put_string("kind", "manual");
t.put_object("data", d);
let mut by = session_user(&nn_sessionid);
if by.is_empty() {
    by = "admin".to_string();
}
match start_run(&id, t, &by, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}
