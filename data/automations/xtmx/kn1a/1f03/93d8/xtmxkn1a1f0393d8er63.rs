let def = match server_def(&server) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let (list, cached) = match crate::automations::mcp::client::tools(&def, flag(&refresh)) {
    Ok(x) => x,
    Err(e) => return mcp_reply_err(&e),
};
let mut o = DataObject::new();
o.put_string("server", &server);
o.put_boolean("cached", cached);
put_json(&mut o, "tools", &Value::Array(list));
flat_ok(o)
