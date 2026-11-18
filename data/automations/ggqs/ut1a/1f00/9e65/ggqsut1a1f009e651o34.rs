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
// Phase 2: the engine's validate() (commands, peers, secrets, step
// references) runs here too.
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
// The webhook token is shown once, when it is made; only its hash is kept.
if !token.is_empty() {
    o.put_string("token", &token);
}
o
