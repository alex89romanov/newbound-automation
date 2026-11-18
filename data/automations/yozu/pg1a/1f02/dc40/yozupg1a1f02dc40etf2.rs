let method = text_of(&nn_method).to_uppercase();
let headers = match &nn_headers { Data::DObject(r) => DataObject::get(*r), _ => DataObject::new() };
let header = |k: &str| headers.try_get_string(k).unwrap_or_default();
if header("CONTENT-LENGTH").trim().parse::<i64>().unwrap_or(0) > MAX_BODY {
    return http(413, "PAYLOAD TOO LARGE", r#"{"status":"err","msg":"The body is larger than 1 MB."}"#);
}
let query = query_pairs(&text_of(&nn_querystring));
let from_query = |k: &str| query.iter().find(|(qk, _)| qk == k).map(|(_, v)| v.clone());
let aid = from_query("id").unwrap_or_else(|| text_of(&id));
let token = {
    let h = header("X-AUTOMATIONS-TOKEN");
    if !h.is_empty() { h } else { from_query("token").unwrap_or_else(|| text_of(&token)) }
};
if !valid_id(&aid) || token.is_empty() {
    return not_found();
}
let rec = match load_automation(&aid) { Ok(r) => r, Err(_) => return not_found() };
let trig = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
let hash = trig.try_get_string("token_hash").unwrap_or_default();
let method_ok = method == "POST" || method == "PUT"
    || (method == "GET" && trig.try_get_boolean("allow_get").unwrap_or(false));
let token_ok = !hash.is_empty() && same(&sha256_hex(&token), &hash);
if !rec.try_get_boolean("enabled").unwrap_or(false)
    || trig.try_get_string("kind").unwrap_or_default() != "webhook"
    || !method_ok || !token_ok {
    return not_found();
}

// The body: raw bytes when the platform kept them (PUT, chunked), else
// what it parsed into params (JSON and forms; a plain-text POST arrives
// parsed as a form and is rebuilt from it).
let ctype = header("CONTENT-TYPE").to_lowercase();
let raw: Vec<u8> = match &nn_body { Data::DBytes(r) => ndata::databytes::DataBytes::get(*r).get_data(), _ => Vec::new() };
let mut t = DataObject::new();
t.put_string("kind", "webhook");
t.put_int("at", now_ms());
t.put_string("method", &method);
let params = match &nn_params { Data::DObject(r) => DataObject::get(*r), _ => DataObject::new() };
let in_query = |k: &str| query.iter().any(|(qk, _)| qk == k);
if !raw.is_empty() {
    let text = String::from_utf8_lossy(&raw).to_string();
    if ctype.contains("json") {
        match DataObject::try_from_string(&text) {
            Ok(o) => t.put_object("body", o),
            Err(_) => t.put_string("body", &text),
        }
    } else {
        t.put_string("body", &text);
    }
} else if ctype.contains("json") || ctype.contains("x-www-form-urlencoded") || ctype.contains("multipart/form-data") {
    let mut b = DataObject::new();
    for (k, v) in params.objects() {
        if !in_query(&k) {
            b.set_property(&k, v);
        }
    }
    t.put_object("body", b);
} else if method == "GET" {
    t.put_null("body");
} else {
    let mut parts = Vec::new();
    for (k, v) in params.objects() {
        if in_query(&k) {
            continue;
        }
        let v = text_of(&v);
        parts.push(if v.is_empty() { k } else { format!("{}={}", k, v) });
    }
    t.put_string("body", &parts.join("&"));
}
let mut q = DataObject::new();
for (k, v) in &query {
    if k != "token" {
        q.put_string(k, v);
    }
}
t.put_object("query", q);
let mut h = DataObject::new();
for (k, v) in headers.objects() {
    let lk = k.to_lowercase();
    if lk == "cookie" || lk == "authorization" || lk == "x-automations-token" {
        continue;
    }
    h.put_string(&lk, &text_of(&v));
}
t.put_object("headers", h);
t.put_object("data", DataObject::new());
match start_run(&aid, t, "webhook", None, 0) {
    Ok(r) => {
        let mut o = DataObject::new();
        o.put_string("status", "ok");
        o.put_string("run", &r.try_get_string("id").unwrap_or_default());
        http(202, "ACCEPTED", &o.to_string())
    }
    Err(_) => not_found(),
}
