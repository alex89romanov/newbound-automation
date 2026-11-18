let _g = lock();
let dir = root();
let mut o = DataObject::new();
match key_store_of(&dir) {
    Ok(ks) => o.put_string("key_store", &ks),
    Err(e) => return reply_err(&e),
}
let count = match std::fs::read_to_string(dir.join("vault.json")) {
    Ok(s) => DataObject::try_from_string(&s).ok()
        .and_then(|v| v.try_get_object("entries").ok())
        .map(|e| e.get_keys().len()).unwrap_or(0),
    Err(_) => 0,
};
o.put_int("count", count as i64);
flat_ok(o)
