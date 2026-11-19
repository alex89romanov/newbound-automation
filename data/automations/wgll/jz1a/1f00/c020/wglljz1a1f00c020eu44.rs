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
let mut o = reply_obj(summary(&r));
if let Err(e) = crate::automations::engine::arm::arm_automation(&r) {
    o.put_string("warning", &e);
}
o
