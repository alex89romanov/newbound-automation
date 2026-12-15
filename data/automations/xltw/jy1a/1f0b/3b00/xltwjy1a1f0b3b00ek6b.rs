let rec = match load_automation(&id) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
let s = match &sample {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(x) if !x.trim().is_empty() => match DataObject::try_from_string(x) {
        Ok(o) => o,
        Err(_) => return reply_err("The sample trigger data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => DataObject::new(),
    _ => return reply_err("The sample trigger data must be a JSON object."),
};
let rt = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
let mut t = test_trigger(&rt, &s);
if let Data::DString(u) = &until {
    let u = u.trim();
    if !u.is_empty() {
        let known = rec.try_get_array("steps").map(|a| a.objects().iter().any(|x| x.object().try_get_string("id").unwrap_or_default() == u)).unwrap_or(false);
        if !known {
            return reply_err(&format!("This automation has no step {}. Save it first, then try again.", u));
        }
        t.put_string("until", u);
    }
}
let mut by = session_user(&nn_sessionid);
if by.is_empty() {
    by = "admin".to_string();
}
match start_run(&id, t, &by, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}
