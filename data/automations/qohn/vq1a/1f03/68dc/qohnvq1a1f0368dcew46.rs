let all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
let mut connected = 0;
let ids = all.get_keys();
for id in &ids {
    let def = ServerDef::from_record(id, &all.get_object(id));
    if status(&def)["connected"] == json!(true) {
        connected += 1;
    }
}
let mut o = DataObject::new();
o.put_int("servers", ids.len() as i64);
o.put_int("connected", connected);
o.put_string("protocol_version", PROTOCOL);
flat_ok(o)
