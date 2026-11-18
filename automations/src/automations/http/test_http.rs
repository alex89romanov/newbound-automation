use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::http::request::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

// automations.http.test_http: the HTTP step's checks, runnable from the
// IDE. Pure URL, query and form handling, plus two real requests to a
// one-shot server on 127.0.0.1 (a JSON answer, and a timeout).

struct Checks {
    list: DataArray,
    all_ok: bool,
}

impl Checks {
    fn add(&mut self, name: &str, ok: bool, detail: &str) {
        let mut c = DataObject::new();
        c.put_string("check", name);
        c.put_string("level", if ok { "pass" } else { "fail" });
        c.put_boolean("ok", ok);
        c.put_string("detail", detail);
        self.list.push_object(c);
        if !ok {
            self.all_ok = false;
        }
    }
}

/// A server on 127.0.0.1 that answers one request with `reply` after
/// `delay`. Returns its base URL.
fn one_shot(reply: &'static str, delay: Duration) -> Option<String> {
    let l = TcpListener::bind("127.0.0.1:0").ok()?;
    let port = l.local_addr().ok()?.port();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
            let mut buf = [0u8; 8192];
            let _ = s.read(&mut buf);
            std::thread::sleep(delay);
            let _ = s.write_all(reply.as_bytes());
        }
    });
    Some(format!("http://127.0.0.1:{}", port))
}

fn req(method: &str, url: &str, timeout: i64) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("method", method);
    o.put_string("url", url);
    o.put_int("timeout_secs", timeout);
    http_request(&o)
}

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_http()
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

pub fn test_http() -> DataObject {
let mut c = Checks { list: DataArray::new(), all_ok: true };

c.add("file: URLs refused", check_url("file:///etc/passwd").is_err(), "");
c.add("data: URLs refused", check_url("data:text/plain,x").is_err(), "");
c.add("https allowed", check_url("https://example.com/a").is_ok(), "");
let q = with_query("https://h/p?x=1#f", &[("a b".to_string(), "&".to_string())]);
c.add("query appended and encoded", q == "https://h/p?x=1&a%20b=%26#f", &q);
let f = form_encode(&[("k".to_string(), "a b".to_string())]);
c.add("form encoded", f == "k=a+b", &f);
c.add("expect", status_ok(404, &Some(vec![404])) && !status_ok(500, &None), "");

let r = req("GET", "file:///etc/passwd", 5);
c.add("file: request is an error", r.get_string("status") == "err", &r.try_get_string("msg").unwrap_or_default());

match one_shot("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nX-Test: yes\r\nContent-Length: 17\r\nConnection: close\r\n\r\n{\"hello\":\"world\"}", Duration::from_millis(0)) {
    Some(base) => {
        let r = req("GET", &format!("{}/x", base), 5);
        let ok = r.get_string("status") == "ok" && r.get_boolean("ok") && r.get_int("http_status") == 200
            && r.get_object("headers").try_get_string("x-test").unwrap_or_default() == "yes"
            && r.get_property("json").is_object() && r.get_object("json").get_string("hello") == "world";
        c.add("GET a local JSON answer", ok, &r.to_string());
    }
    None => c.add("GET a local JSON answer", false, "could not open a local port"),
}
match one_shot("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n", Duration::from_secs(3)) {
    Some(base) => {
        let r = req("GET", &base, 1);
        let ok = r.get_string("status") == "ok" && !r.get_boolean("ok") && r.try_get_string("error").unwrap_or_default().contains("timed out after 1 s");
        c.add("timeout is ok false with a sentence", ok, &r.to_string());
    }
    None => c.add("timeout is ok false with a sentence", false, "could not open a local port"),
}

let mut o = DataObject::new();
o.put_string("status", "ok");
o.put_boolean("all_ok", c.all_ok);
o.put_array("checks", c.list);
o

}
