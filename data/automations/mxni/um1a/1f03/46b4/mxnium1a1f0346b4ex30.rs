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
