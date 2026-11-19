let note_s = match &note {
    Data::DString(s) => s.clone(),
    _ => String::new(),
};
let by = session_user(&nn_sessionid);
let res = {
    let _g = lock();
    match root_dir() {
        Ok(d) => set_in(&d, &os_keychain(), &wanted_store(), name.trim(), kind.trim(), &value, &note_s, &by),
        Err(e) => Err(e),
    }
};
wipe(value);
match res {
    Ok(o) => flat_ok(o),
    Err(e) => reply_err(&e),
}
