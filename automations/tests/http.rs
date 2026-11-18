//! automations.http (2-SCRIPTS H1): H01-H07 over HTTP, against a small
//! server the test runs on 127.0.0.1 (std only, any OS).

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const PARAMS: [&str; 11] = ["method", "url", "headers", "query", "json", "body", "form", "timeout_secs", "follow_redirects", "expect", "redact"];

fn args(given: &[(&str, &str)]) -> String {
    let mut parts = Vec::new();
    for p in PARAMS {
        let v = given.iter().find(|(k, _)| *k == p).map(|(_, v)| v.to_string());
        let v = v.unwrap_or_else(|| if p == "method" || p == "url" { "\"\"".to_string() } else { "null".to_string() });
        parts.push(format!("\"{}\":{}", p, v));
    }
    format!("{{{}}}", parts.join(","))
}

fn request(c: &mut Client, given: &[(&str, &str)]) -> DataObject {
    c.exec_cmd("automations", "http", "request", &args(given)).json()
}

fn sent(c: &mut Client, given: &[(&str, &str)]) -> DataObject {
    let j = request(c, given);
    assert_eq!(j.get_string("status"), "ok", "the request should have been made: {}", j.to_string());
    j
}

fn q(s: &str) -> String {
    format!("\"{}\"", s)
}

// ---- the test server ----

struct Req {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

fn read_request(s: &mut TcpStream) -> Option<Req> {
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if s.read(&mut b).ok()? == 0 {
            return None;
        }
        head.push(b[0]);
    }
    let text = String::from_utf8_lossy(&head).to_string();
    let mut lines = text.split("\r\n");
    let first: Vec<&str> = lines.next()?.split(' ').collect();
    let mut headers = Vec::new();
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_lowercase(), v.trim().to_string()));
        }
    }
    let len: usize = headers.iter().find(|(k, _)| k == "content-length").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
    let mut body = vec![0u8; len];
    s.read_exact(&mut body).ok()?;
    Some(Req { method: first[0].to_string(), path: first.get(1).unwrap_or(&"/").to_string(), headers, body })
}

fn respond(s: &mut TcpStream, status: &str, headers: &[(&str, String)], body: &[u8]) {
    let mut out = format!("HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n", status, body.len());
    for (k, v) in headers {
        out += &format!("{}: {}\r\n", k, v);
    }
    out += "\r\n";
    let _ = s.write_all(out.as_bytes());
    let _ = s.write_all(body);
}

/// Starts the server; returns its port. It lives until the test ends.
fn server() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            std::thread::spawn(move || handle(s, port));
        }
    });
    port
}

fn handle(mut s: TcpStream, port: u16) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let r = match read_request(&mut s) {
        Some(r) => r,
        None => return,
    };
    let json = ("Content-Type", "application/json".to_string());
    let path = r.path.split('?').next().unwrap_or("").to_string();
    match path.as_str() {
        "/json" => respond(&mut s, "200 OK", &[json, ("X-Test", "yes".into())], br#"{"items":[{"name":"a"}],"n":2}"#),
        "/echo" => {
            let mut o = DataObject::new();
            o.put_string("method", &r.method);
            o.put_string("path", &r.path);
            let mut h = DataObject::new();
            for (k, v) in &r.headers {
                h.put_string(k, v);
            }
            o.put_object("headers", h);
            o.put_string("body", &String::from_utf8_lossy(&r.body));
            respond(&mut s, "200 OK", &[json], o.to_string().as_bytes());
        }
        "/slow" => {
            std::thread::sleep(Duration::from_secs(4));
            respond(&mut s, "200 OK", &[], b"late");
        }
        "/redirect-away" => respond(&mut s, "302 Found", &[("Location", format!("http://localhost:{}/echo", port))], b""),
        "/status/404" => respond(&mut s, "404 Not Found", &[], b"nope"),
        "/big" => respond(&mut s, "200 OK", &[("Content-Type", "text/plain".into())], &vec![b'x'; 3 * 1024 * 1024]),
        _ => respond(&mut s, "500 Internal Server Error", &[], b"unknown path"),
    }
}

// ---- the cases ----

#[test]
fn h01_get_status_headers_and_json() {
    let port = server();
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = sent(&mut c, &[("method", &q("GET")), ("url", &q(&format!("http://127.0.0.1:{}/json", port)))]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert_eq!(j.get_int("http_status"), 200);
    let h = j.get_object("headers");
    assert_eq!(h.get_string("x-test"), "yes");
    assert_eq!(h.get_string("content-type"), "application/json");
    let body = j.get_object("json");
    assert_eq!(body.get_int("n"), 2);
    assert_eq!(body.get_array("items").get_object(0).get_string("name"), "a");
    assert_eq!(j.get_string("body_text"), r#"{"items":[{"name":"a"}],"n":2}"#);
    assert!(j.has("ms"));
    assert_eq!(j.get_string("url"), format!("http://127.0.0.1:{}/json", port));
    // query is appended URL-encoded.
    let j = sent(&mut c, &[("url", &q(&format!("http://127.0.0.1:{}/echo?x=1", port))), ("query", r#"{"q":"a b&c"}"#)]);
    assert_eq!(j.get_object("json").get_string("path"), "/echo?x=1&q=a%20b%26c");
    assert_eq!(j.get_object("json").get_string("method"), "GET");
}

#[test]
fn h02_bodies_arrive_as_sent() {
    let port = server();
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let url = q(&format!("http://127.0.0.1:{}/echo", port));
    let j = sent(&mut c, &[("method", &q("POST")), ("url", &url), ("json", r#"{"text":"héllo","n":[1,2]}"#)]);
    let e = j.get_object("json");
    assert_eq!(e.get_string("method"), "POST");
    assert_eq!(e.get_object("headers").get_string("content-type"), "application/json");
    let sent_back = DataObject::from_string(&e.get_string("body"));
    assert_eq!(sent_back.get_string("text"), "héllo");
    assert_eq!(sent_back.get_array("n").len(), 2);

    let j = sent(&mut c, &[("method", &q("PUT")), ("url", &url), ("form", r#"{"a b":"c=d&e"}"#)]);
    let e = j.get_object("json");
    assert_eq!(e.get_string("method"), "PUT");
    assert_eq!(e.get_object("headers").get_string("content-type"), "application/x-www-form-urlencoded");
    assert_eq!(e.get_string("body"), "a+b=c%3Dd%26e");

    let j = sent(&mut c, &[("method", &q("PATCH")), ("url", &url), ("body", &q("raw text ✓")), ("headers", r#"{"Content-Type":"text/x-custom","X-One":"1"}"#)]);
    let e = j.get_object("json");
    assert_eq!(e.get_string("body"), "raw text ✓");
    assert_eq!(e.get_object("headers").get_string("content-type"), "text/x-custom");
    assert_eq!(e.get_object("headers").get_string("x-one"), "1");

    // At most one body; GET has none.
    for bad in [vec![("method", q("POST")), ("url", url.clone()), ("json", "{}".into()), ("body", q("x"))],
                vec![("method", q("GET")), ("url", url.clone()), ("body", q("x"))]] {
        let given: Vec<(&str, &str)> = bad.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let j = request(&mut c, &given);
        assert_eq!(j.get_string("status"), "err", "{}", j.to_string());
    }
}

#[test]
fn h03_timeout_is_a_result_with_a_sentence() {
    let port = server();
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = sent(&mut c, &[("url", &q(&format!("http://127.0.0.1:{}/slow", port))), ("timeout_secs", "1")]);
    assert!(!j.get_boolean("ok"));
    assert!(j.get_string("error").contains("timed out after 1 s"), "{}", j.to_string());
    // A refused connection is also a result.
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let j = sent(&mut c, &[("url", &q(&format!("http://127.0.0.1:{}/", closed)))]);
    assert!(!j.get_boolean("ok"));
    assert!(!j.get_string("error").is_empty(), "{}", j.to_string());
}

#[test]
fn h04_redirect_to_another_host_drops_authorization() {
    let port = server();
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = sent(&mut c, &[("url", &q(&format!("http://127.0.0.1:{}/redirect-away", port))),
                           ("headers", r#"{"Authorization":"Bearer au-h04-token","X-Keep":"kept"}"#)]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    let e = j.get_object("json");
    assert_eq!(e.get_string("path"), "/echo");
    let h = e.get_object("headers");
    assert!(!h.has("authorization"), "Authorization reached the other host: {}", h.to_string());
    assert_eq!(j.get_string("url"), format!("http://localhost:{}/echo", port));
    // With follow_redirects false, the 302 itself is the answer.
    let j = sent(&mut c, &[("url", &q(&format!("http://127.0.0.1:{}/redirect-away", port))), ("follow_redirects", "false"), ("expect", "[302]")]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert_eq!(j.get_int("http_status"), 302);
}

#[test]
fn h05_only_http_and_https() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    for url in ["file:///etc/passwd", "data:text/plain,hi", "ftp://127.0.0.1/x"] {
        let j = request(&mut c, &[("url", &q(url))]);
        assert_eq!(j.get_string("status"), "err", "{} must be refused: {}", url, j.to_string());
        assert!(j.get_string("msg").contains("aren't allowed"), "{}", j.to_string());
    }
}

#[test]
fn h06_expect_decides_ok() {
    let port = server();
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let url = q(&format!("http://127.0.0.1:{}/status/404", port));
    let j = sent(&mut c, &[("url", &url)]);
    assert!(!j.get_boolean("ok"));
    assert_eq!(j.get_int("http_status"), 404);
    assert!(j.get_string("error").contains("404"), "{}", j.to_string());
    let j = sent(&mut c, &[("url", &url), ("expect", "[404]")]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert_eq!(j.get_string("body_text"), "nope");
}

#[test]
fn h07_big_body_is_cut_to_1_mb_with_a_note() {
    let port = server();
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = sent(&mut c, &[("url", &q(&format!("http://127.0.0.1:{}/big", port)))]);
    assert!(j.get_boolean("ok"), "status {}", j.get_int("http_status"));
    assert_eq!(j.get_string("body_text").len(), 1024 * 1024);
    assert!(j.get_boolean("truncated"));
    assert_eq!(j.get_int("body_bytes"), 3 * 1024 * 1024);
    assert!(j.get_string("note").contains("only the first 1048576"), "{}", j.get_string("note"));
    assert!(j.get_property("json").is_null());
}

#[test]
fn h08_admins_only() {
    let inst = Instance::start();
    for cmd in ["request", "test_http"] {
        let a = if cmd == "request" { args(&[("url", "\"http://127.0.0.1:9/\"")]) } else { "{}".to_string() };
        for mut c in [inst.login_user(), inst.client()] {
            let j = c.exec_cmd("automations", "http", cmd, &a).json();
            assert_eq!(j.get_string("status"), "err", "{} must be refused: {}", cmd, j.to_string());
            assert!(j.get_string("msg").contains("UNAUTHORIZED"), "{}: {}", cmd, j.to_string());
        }
    }
}

#[test]
fn h09_in_store_checks_pass() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = c.exec_cmd("automations", "http", "test_http", "{}").json();
    assert_eq!(j.get_string("status"), "ok", "{}", j.to_string());
    assert!(j.get_boolean("all_ok"), "{}", j.to_string());
}
