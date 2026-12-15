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
