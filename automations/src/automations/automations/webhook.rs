use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::start_run;
use crate::automations::automations::save::sha256_hex;

// The webhook entry point (00-COMMON 4.6). Anonymous: the token is the
// only credential. Every failure but an oversized body answers the same
// 404, so the URL can't be used to probe ids.

pub const MAX_BODY: i64 = 1_048_576;

/// An HTTP answer through the platform's nn_http opt-in.
pub fn http(code: i64, msg: &str, json: &str) -> DataObject {
    let mut o = DataObject::new();
    o.put_boolean("nn_http", true);
    o.put_string("status", if code < 400 { "ok" } else { "err" });
    o.put_int("code", code);
    o.put_string("msg", msg);
    o.put_string("mimetype", "application/json");
    o.put_string("body", json);
    o
}

pub fn not_found() -> DataObject {
    http(404, "NOT FOUND", r#"{"status":"err","msg":"Not found"}"#)
}

/// Same result for equal strings whatever their content, so the answer
/// time says nothing about how much of a token was right.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = (a.len() ^ b.len()) as u32;
    for i in 0..a.len().max(b.len()) {
        diff |= (*a.get(i).unwrap_or(&0) ^ *b.get(i).unwrap_or(&0)) as u32;
    }
    diff == 0
}

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < b.len() => {
                match std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()).ok_or(()) {
                    Ok(v) => { out.push(v); i += 3; }
                    Err(_) => { out.push(b'%'); i += 1; }
                }
            }
            c => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

/// The query string as ordered (key, value) pairs.
pub fn query_pairs(q: &str) -> Vec<(String, String)> {
    q.split('&').filter(|p| !p.is_empty()).map(|p| match p.split_once('=') {
        Some((k, v)) => (url_decode(k), url_decode(v)),
        None => (url_decode(p), String::new()),
    }).collect()
}

fn text_of(d: &Data) -> String {
    match d {
        Data::DString(s) => s.clone(),
        Data::DNull => String::new(),
        other => Data::as_string(other.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn query_and_compare() {
        assert_eq!(query_pairs("id=a1&token=x%2By&q=a+b&flag"), vec![
            ("id".into(), "a1".into()), ("token".into(), "x+y".into()), ("q".into(), "a b".into()), ("flag".into(), "".into())]);
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd") && !same("abc", "ab") && !same("", "a"));
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["id", "token", "nn_method", "nn_headers", "nn_params", "nn_body", "nn_querystring"] {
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
        let arg_0: Data = o.get_property("id");
        let arg_1: Data = o.get_property("token");
        let arg_2: Data = o.get_property("nn_method");
        let arg_3: Data = o.get_property("nn_headers");
        let arg_4: Data = o.get_property("nn_params");
        let arg_5: Data = o.get_property("nn_body");
        let arg_6: Data = o.get_property("nn_querystring");
        webhook(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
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

pub fn webhook(id: Data, token: Data, nn_method: Data, nn_headers: Data, nn_params: Data, nn_body: Data, nn_querystring: Data) -> DataObject {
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

}
