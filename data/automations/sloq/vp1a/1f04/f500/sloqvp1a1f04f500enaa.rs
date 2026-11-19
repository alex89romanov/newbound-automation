let def = match server_def(&server) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let origin_s = match &origin {
    Data::DString(s) if !s.trim().is_empty() => s.trim().to_string(),
    _ => default_origin(),
};
let by = session_user(&nn_sessionid);
match crate::automations::mcp::client::oauth_start(&def, &origin_s, &nn_sessionid, &by) {
    Ok(v) => {
        let mut o = DataObject::new();
        o.put_string("server", &server);
        if let Value::Object(m) = v {
            for (k, x) in m.iter() {
                put_json(&mut o, k, x);
            }
        }
        o.put_string("note", "Open the address in a new tab and sign in there. The sign-in service sends your browser back to the redirect address, so it must be reachable from this browser.");
        flat_ok(o)
    }
    Err(e) => reply_err(&e),
}
