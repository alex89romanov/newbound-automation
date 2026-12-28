let on = match enabled {
    Data::DBoolean(_) | Data::DString(_) | Data::DInt(_) => flag(&enabled),
    _ => return reply_err("Say whether to turn it on: enabled true or false."),
};
let mut r = match load_automation(&id) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
r.put_boolean("enabled", on);
r.put_int("updated", now_ms());
if let Err(e) = store_automation(&r) {
    return reply_err(&e);
}
// Armed first, so the reply's next_run and arm_error are the new ones.
let armed = crate::automations::engine::arm::arm_automation(&r);
let mut o = reply_obj(summary(&r));
if let Err(e) = armed {
    o.put_string("warning", &e);
}
o
