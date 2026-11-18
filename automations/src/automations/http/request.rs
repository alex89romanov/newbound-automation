use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::scripts::run::{list_param, map_param, mask, text_param, timeout_param, url_encode};
use std::io::Read;
use std::time::{Duration, Instant};

// automations.http.request (2-SCRIPTS H1): a generic HTTP client step, so
// Slack, Discord, ntfy or any REST API works without a connector. ureq
// with rustls: TLS certificates are always verified (webpki roots), there
// is no switch to turn that off. Response bodies are data: kept as text
// and parsed as JSON when they are JSON, never evaluated.
//
// API for the engine: http_request(&params) -> DataObject, same params and
// reply as the command, absent keys are fine.

pub const METHODS: [&str; 6] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"];
pub const DEFAULT_TIMEOUT_SECS: u64 = 30;
pub const MAX_TIMEOUT_SECS: u64 = 600;
pub const MAX_REDIRECTS: u32 = 5;
/// Response body kept in the reply.
pub const MAX_BODY: usize = 1024 * 1024;
/// Read (and count) at most this much of a response before giving up.
pub const MAX_READ: u64 = 64 * 1024 * 1024;

/// Refuses anything but an absolute http(s) URL with a host.
pub fn check_url(url: &str) -> Result<(), String> {
    let u = url.trim();
    if u.is_empty() {
        return Err("Give the URL to request.".to_string());
    }
    let scheme = match u.find(':') {
        Some(i) => u[..i].to_lowercase(),
        None => return Err(format!("{} isn't a full URL: start it with https:// or http://.", u)),
    };
    if scheme != "http" && scheme != "https" {
        return Err(format!("Only http and https URLs can be requested; {}: URLs aren't allowed.", scheme));
    }
    let rest = &u[scheme.len() + 1..];
    if !rest.starts_with("//") {
        return Err(format!("{} isn't a full URL: start it with {}://.", u, scheme));
    }
    let authority = rest[2..].split(|c| c == '/' || c == '?' || c == '#').next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    if host.is_empty() || host.starts_with(':') {
        return Err(format!("{} has no host name.", u));
    }
    if u.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("The URL has spaces or control characters in it; URL-encode them (use query for parameters).".to_string());
    }
    Ok(())
}

/// The URL with `query` appended (URL-encoded), before any #fragment.
pub fn with_query(url: &str, query: &[(String, String)]) -> String {
    if query.is_empty() {
        return url.to_string();
    }
    let (base, frag) = match url.find('#') {
        Some(i) => (&url[..i], &url[i..]),
        None => (url, ""),
    };
    let q = query.iter().map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v))).collect::<Vec<_>>().join("&");
    let sep = if !base.contains('?') { "?" } else if base.ends_with('?') || base.ends_with('&') { "" } else { "&" };
    format!("{}{}{}{}", base, sep, q, frag)
}

/// application/x-www-form-urlencoded.
pub fn form_encode(form: &[(String, String)]) -> String {
    let enc = |s: &str| url_encode(s).replace("%20", "+");
    form.iter().map(|(k, v)| format!("{}={}", enc(k), enc(v))).collect::<Vec<_>>().join("&")
}

/// Is this status what the step expects? Default 200-299.
pub fn status_ok(status: u16, expect: &Option<Vec<u16>>) -> bool {
    match expect {
        Some(list) => list.contains(&status),
        None => (200..300).contains(&status),
    }
}

/// expect: a list of status codes (numbers or numeric strings).
pub fn expect_param(d: &Data) -> Result<Option<Vec<u16>>, String> {
    let bad = || "expect must be a list of HTTP status codes, e.g. [200, 201].".to_string();
    let list = match d {
        Data::DInt(i) => vec![i.to_string()],
        _ => match list_param(d, "expect").map_err(|_| bad())? {
            None => return Ok(None),
            Some(l) => l,
        },
    };
    if list.is_empty() {
        return Ok(None);
    }
    let mut v = Vec::new();
    for s in list {
        let n: u16 = s.trim().parse().map_err(|_| bad())?;
        if !(100..=599).contains(&n) {
            return Err(bad());
        }
        v.push(n);
    }
    Ok(Some(v))
}

/// The host of a checked URL, for sentences.
pub fn host_of(url: &str) -> String {
    let rest = url.splitn(2, "://").nth(1).unwrap_or(url);
    let authority = rest.split(|c| c == '/' || c == '?' || c == '#').next().unwrap_or("");
    authority.rsplit('@').next().unwrap_or("").to_string()
}

/// What went wrong on the network, as a sentence.
pub fn network_sentence(kind: &str, host: &str, secs: u64, detail: &str) -> String {
    match kind {
        "timeout" => format!("The request to {} timed out after {} s.", host, secs),
        "dns" => format!("Couldn't find the host {} (DNS lookup failed).", host),
        "refused" => format!("{} refused the connection (nothing is listening there).", host),
        "connect" => format!("Couldn't connect to {}.", host),
        "redirects" => format!("{} redirected more than {} times; stopped.", host, MAX_REDIRECTS),
        "tls" => format!("The secure connection to {} failed (TLS): {}. Certificates are always checked.", host, detail),
        _ => format!("The request to {} failed: {}.", host, detail),
    }
}

fn classify(e: &ureq::Error) -> &'static str {
    match e {
        ureq::Error::Timeout(_) => "timeout",
        ureq::Error::HostNotFound => "dns",
        ureq::Error::ConnectionFailed => "connect",
        ureq::Error::TooManyRedirects => "redirects",
        ureq::Error::Io(io) => match io.kind() {
            std::io::ErrorKind::ConnectionRefused => "refused",
            std::io::ErrorKind::TimedOut => "timeout",
            _ => "other",
        },
        other => {
            let s = other.to_string().to_lowercase();
            if s.contains("tls") || s.contains("certificate") || s.contains("rustls") || s.contains("handshake") {
                "tls"
            } else if s.contains("timed out") || s.contains("timeout") {
                "timeout"
            } else {
                "other"
            }
        }
    }
}

fn header_get<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers.iter().rev().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

fn param(o: &DataObject, k: &str) -> Data {
    if o.has(k) { o.get_property(k) } else { Data::DNull }
}

fn present(d: &Data) -> bool {
    match d {
        Data::DNull => false,
        Data::DString(s) => !s.is_empty(),
        _ => true,
    }
}

/// The JSON text for the json param: objects and lists as JSON; a string
/// that holds a JSON object or list is sent as is; other strings and
/// scalars as JSON values.
pub fn json_text(d: &Data) -> String {
    match d {
        Data::DObject(_) => d.object().to_string(),
        Data::DArray(_) => d.array().to_string(),
        Data::DString(s) => {
            let t = s.trim();
            if (t.starts_with('{') || t.starts_with('[')) && serde_json::from_str::<serde_json::Value>(t).is_ok() {
                t.to_string()
            } else {
                serde_json::Value::String(s.clone()).to_string()
            }
        }
        Data::DInt(i) => i.to_string(),
        Data::DFloat(f) => f.to_string(),
        Data::DBoolean(b) => b.to_string(),
        _ => "null".to_string(),
    }
}

/// A response body as JSON, when it is exactly one JSON value.
fn parse_json(text: &str) -> Option<Data> {
    let t = text.trim();
    if t.is_empty() || serde_json::from_str::<serde_json::Value>(t).is_err() {
        return None;
    }
    DataObject::try_from_string(&format!("{{\"v\":{}}}", t)).ok().map(|o| o.get_property("v"))
}

pub fn http_request(o: &DataObject) -> DataObject {
    request_with(
        &text_param(&param(o, "method")).unwrap_or_default(),
        &text_param(&param(o, "url")).unwrap_or_default(),
        &param(o, "headers"), &param(o, "query"), &param(o, "json"), &param(o, "body"), &param(o, "form"),
        &param(o, "timeout_secs"), &param(o, "follow_redirects"), &param(o, "expect"), &param(o, "redact"),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn request_with(method: &str, url: &str, headers: &Data, query: &Data, json: &Data, body: &Data, form: &Data,
                    timeout_secs: &Data, follow_redirects: &Data, expect: &Data, redact: &Data) -> DataObject {
    match send(method, url, headers, query, json, body, form, timeout_secs, follow_redirects, expect, redact) {
        Ok(o) => o,
        Err(m) => reply_err(&m),
    }
}

#[allow(clippy::too_many_arguments)]
fn send(method: &str, url: &str, headers: &Data, query: &Data, json: &Data, body: &Data, form: &Data,
        timeout_secs: &Data, follow_redirects: &Data, expect: &Data, redact: &Data) -> Result<DataObject, String> {
    let method = if method.trim().is_empty() { "GET".to_string() } else { method.trim().to_uppercase() };
    if !METHODS.contains(&method.as_str()) {
        return Err(format!("{} isn't a method this step sends. Use one of: {}.", method, METHODS.join(", ")));
    }
    check_url(url)?;
    let mut headers = map_param(headers, "headers")?;
    let query = map_param(query, "query")?;
    let timeout = timeout_param(timeout_secs, DEFAULT_TIMEOUT_SECS, MAX_TIMEOUT_SECS)?;
    let follow = match follow_redirects {
        Data::DNull => true,
        Data::DString(s) if s.is_empty() => true,
        d => flag(d),
    };
    let expect = expect_param(expect)?;
    let redact = list_param(redact, "redact")?.unwrap_or_default();

    let bodies = [present(json), present(body), present(form)].iter().filter(|b| **b).count();
    if bodies > 1 {
        return Err("Give at most one of json, body and form.".to_string());
    }
    let payload: Option<(Vec<u8>, &str)> = if present(json) {
        Some((json_text(json).into_bytes(), "application/json"))
    } else if present(body) {
        Some((text_param(body).ok_or_else(|| "body must be text (use json for an object).".to_string())?.into_bytes(), "text/plain; charset=utf-8"))
    } else if present(form) {
        Some((form_encode(&map_param(form, "form")?).into_bytes(), "application/x-www-form-urlencoded"))
    } else {
        None
    };
    if payload.is_some() && (method == "GET" || method == "HEAD") {
        return Err(format!("{} requests don't send a body; put parameters in query.", method));
    }
    if let Some((_, ct)) = &payload {
        if header_get(&headers, "content-type").is_none() {
            headers.push(("Content-Type".to_string(), ct.to_string()));
        }
    }

    let full_url = with_query(url.trim(), &query);
    let host = host_of(&full_url);
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(timeout)))
        .max_redirects(if follow { MAX_REDIRECTS } else { 0 })
        .max_redirects_will_error(follow)
        .redirect_auth_headers(ureq::config::RedirectAuthHeaders::SameHost)
        .user_agent("newbound-automations")
        .build();
    let agent: ureq::Agent = config.into();

    let mut rb = ureq::http::Request::builder().method(method.as_str()).uri(full_url.as_str());
    for (k, v) in &headers {
        rb = rb.header(k.as_str(), v.as_str());
    }
    let started = Instant::now();
    let result = match payload {
        Some((bytes, _)) => {
            let req = rb.body(bytes).map_err(|e| format!("The request can't be built: {}.", e))?;
            agent.run(req)
        }
        None => {
            let req = rb.body(()).map_err(|e| format!("The request can't be built: {}.", e))?;
            agent.run(req)
        }
    };

    let mut r = DataObject::new();
    r.put_string("status", "ok");
    r.put_string("method", &method);
    let mut res = match result {
        Ok(res) => res,
        Err(e) => {
            r.put_boolean("ok", false);
            r.put_null("http_status");
            r.put_string("error", &mask(&network_sentence(classify(&e), &host, timeout, &e.to_string()), &redact));
            r.put_int("ms", started.elapsed().as_millis() as i64);
            r.put_string("url", &mask(&full_url, &redact));
            return Ok(r);
        }
    };
    let status = res.status().as_u16();
    let mut hdrs = DataObject::new();
    for (name, value) in res.headers().iter() {
        let k = name.as_str().to_lowercase();
        let v = mask(&String::from_utf8_lossy(value.as_bytes()), &redact);
        let v = if hdrs.has(&k) { format!("{}, {}", hdrs.get_string(&k), v) } else { v };
        hdrs.put_string(&k, &v);
    }
    let final_url = {
        use ureq::ResponseExt;
        res.get_uri().to_string()
    };

    // Keep the first MAX_BODY bytes, count the rest.
    let mut kept: Vec<u8> = Vec::new();
    let mut total: u64 = 0;
    let mut read_error = None;
    {
        let mut reader = res.body_mut().with_config().limit(MAX_READ).reader();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    total += n as u64;
                    let room = MAX_BODY.saturating_sub(kept.len()).min(n);
                    kept.extend_from_slice(&buf[..room]);
                }
                Err(e) => {
                    read_error = Some(e.to_string());
                    break;
                }
            }
        }
    }
    let truncated = total > kept.len() as u64 || read_error.is_some();
    let text = mask(&String::from_utf8_lossy(&kept), &redact);

    r.put_boolean("ok", status_ok(status, &expect) && read_error.is_none());
    r.put_int("http_status", status as i64);
    r.put_object("headers", hdrs);
    r.put_string("body_text", &text);
    r.put_int("body_bytes", total as i64);
    r.put_boolean("truncated", truncated);
    match if truncated { None } else { parse_json(&text) } {
        Some(v) => r.set_property("json", v),
        None => r.put_null("json"),
    }
    if let Some(e) = read_error {
        let msg = if e.to_lowercase().contains("timed out") || e.to_lowercase().contains("timeout") {
            network_sentence("timeout", &host, timeout, "")
        } else {
            format!("The response from {} broke off after {} bytes: {}.", host, total, e)
        };
        r.put_string("error", &mask(&msg, &redact));
    } else if truncated {
        r.put_string("note", &format!("The body was {} bytes; only the first {} are kept.", total, kept.len()));
    }
    if !status_ok(status, &expect) && !r.has("error") {
        let want = match &expect {
            Some(l) => l.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", "),
            None => "200-299".to_string(),
        };
        r.put_string("error", &format!("{} answered HTTP {}; expected {}.", host, status, want));
    }
    r.put_int("ms", started.elapsed().as_millis() as i64);
    r.put_string("url", &mask(&final_url, &redact));
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kv(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn only_http_and_https() {
        assert!(check_url("https://example.com/x?y=1").is_ok());
        assert!(check_url("HTTP://127.0.0.1:8080").is_ok());
        assert!(check_url("http://[::1]:80/").is_ok());
        for bad in ["file:///etc/passwd", "data:text/plain,hi", "ftp://x/y", "javascript:alert(1)", "gopher://h"] {
            let e = check_url(bad).unwrap_err();
            assert!(e.contains("aren't allowed"), "{}: {}", bad, e);
        }
        assert!(check_url("").is_err());
        assert!(check_url("example.com").is_err());
        assert!(check_url("http:/x").is_err());
        assert!(check_url("http://").is_err());
        assert!(check_url("http://a b/").is_err());
    }

    #[test]
    fn query_is_appended_encoded() {
        let q = kv(&[("q", "a b&c"), ("n", "1")]);
        assert_eq!(with_query("https://h/p", &q), "https://h/p?q=a%20b%26c&n=1");
        assert_eq!(with_query("https://h/p?x=1", &q), "https://h/p?x=1&q=a%20b%26c&n=1");
        assert_eq!(with_query("https://h/p?#top", &q[1..]), "https://h/p?n=1#top");
        assert_eq!(with_query("https://h/p", &[]), "https://h/p");
    }

    #[test]
    fn forms_and_expect() {
        assert_eq!(form_encode(&kv(&[("a b", "c=d"), ("é", "1")])), "a+b=c%3Dd&%C3%A9=1");
        assert!(status_ok(204, &None));
        assert!(!status_ok(404, &None));
        assert!(status_ok(404, &Some(vec![404])));
        assert!(!status_ok(200, &Some(vec![404])));
    }

    #[test]
    fn sentences_name_the_host() {
        assert_eq!(network_sentence("timeout", "h:1", 3, ""), "The request to h:1 timed out after 3 s.");
        assert!(network_sentence("dns", "nowhere.invalid", 3, "").contains("DNS"));
        assert!(network_sentence("refused", "127.0.0.1:9", 3, "").contains("refused"));
        assert!(network_sentence("tls", "h", 3, "bad cert").contains("Certificates are always checked"));
        assert_eq!(host_of("https://user:pw@example.com:8443/a?b#c"), "example.com:8443");
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["method", "url", "headers", "query", "json", "body", "form", "timeout_secs", "follow_redirects", "expect", "redact"] {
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
        let arg_0: String = o.get_string("method");
        let arg_1: String = o.get_string("url");
        let arg_2: Data = o.get_property("headers");
        let arg_3: Data = o.get_property("query");
        let arg_4: Data = o.get_property("json");
        let arg_5: Data = o.get_property("body");
        let arg_6: Data = o.get_property("form");
        let arg_7: Data = o.get_property("timeout_secs");
        let arg_8: Data = o.get_property("follow_redirects");
        let arg_9: Data = o.get_property("expect");
        let arg_10: Data = o.get_property("redact");
        request(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6, arg_7, arg_8, arg_9, arg_10)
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

pub fn request(method: String, url: String, headers: Data, query: Data, json: Data, body: Data, form: Data, timeout_secs: Data, follow_redirects: Data, expect: Data, redact: Data) -> DataObject {
request_with(&method, &url, &headers, &query, &json, &body, &form, &timeout_secs, &follow_redirects, &expect, &redact)

}
