// Create (no id) or replace (the id of a stored automation). The caller
// becomes the owner: runs execute with the owner's permissions.
let user = session_user(&nn_sessionid);
if user.is_empty() {
    return reply_err("Sign in to save an automation: it runs with the permissions of the person who saves it.");
}
let input = match automation {
    Data::DObject(r) => DataObject::get(r),
    Data::DString(s) => match DataObject::try_from_string(&s) {
        Ok(o) => o,
        Err(_) => return reply_err("The automation is not valid JSON."),
    },
    _ => return reply_err("Send the automation to save."),
};
let previous = if input.has("id") {
    match input.get_property("id") {
        Data::DNull => None,
        Data::DString(id) => {
            if !valid_id(&id) {
                return reply_err(&format!("'{}' is not a valid automation id.", id));
            }
            match load_automation(&id) {
                Ok(p) => Some(p),
                Err(e) => return reply_err(&e),
            }
        }
        _ => return reply_err("The id must be text."),
    }
} else {
    None
};
let (mut rec, needs_token) = match normalize(&input, previous.as_ref(), &user, now_ms(), flag(&regenerate_token)) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
// Everything that must hold on this instance: commands, step kinds,
// peers, secrets, step references, the trigger's own fields.
let problems = crate::automations::engine::check::validate(
    &rec, &crate::automations::engine::check::view_of_instance(), &crate::automations::engine::check::cron_check);
if !problems.is_empty() {
    let mut o = reply_err(&problems.join(" "));
    let mut a = DataArray::new();
    for p in &problems {
        a.push_string(p);
    }
    o.put_array("problems", a);
    return o;
}
let mut token = String::new();
if needs_token {
    token = match new_token() {
        Ok(t) => t,
        Err(e) => return reply_err(&e),
    };
    let mut t = rec.get_object("trigger");
    t.put_string("token_hash", &sha256_hex(&token));
    rec.put_object("trigger", t);
}
if let Err(e) = store_automation(&rec) {
    return reply_err(&e);
}
let mut o = reply_obj(public_record(&rec));
// Arm (or disarm) its trigger now; a problem is reported, the save stands.
if let Err(e) = crate::automations::engine::arm::arm_automation(&rec) {
    o.put_string("warning", &e);
}
// The webhook token is shown once, when it is made; only its hash is kept.
if !token.is_empty() {
    o.put_string("token", &token);
}
o
