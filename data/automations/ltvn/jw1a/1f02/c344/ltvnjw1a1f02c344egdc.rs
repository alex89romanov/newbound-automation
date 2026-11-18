// Arms (or, when it is off, disarms) one automation's trigger.
let rec = match load_automation(&automation) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
let res = arm_automation(&rec);
let mut o = DataObject::new();
o.put_string("automation", &automation);
o.put_boolean("enabled", rec.try_get_boolean("enabled").unwrap_or(false));
match next_run_of(&automation) { Some(t) => o.put_int("next_run", t), None => o.put_null("next_run") }
match res {
    Ok(_) => reply_obj(o),
    Err(e) => reply_err(&e),
}
