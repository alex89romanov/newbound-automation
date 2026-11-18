let user = session_user(&nn_sessionid);
if user.is_empty() {
    return reply_err("Sign in to copy an automation: the copy runs with your permissions.");
}
let src = match load_automation(&id) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
let mut input = src.deep_copy();
input.remove_property("id");
let name: String = format!("{} (copy)", src.try_get_string("name").unwrap_or_default())
    .chars().take(200).collect();
input.put_string("name", &name);
input.put_boolean("enabled", false);
// normalize() never carries a token hash over, so a webhook copy has no
// token until it is saved again (which makes one).
let (rec, _needs_token) = match normalize(&input, None, &user, now_ms(), false) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
if let Err(e) = store_automation(&rec) {
    return reply_err(&e);
}
reply_obj(public_record(&rec))
