use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::automations::save::summary;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id", "enabled"], || {
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("enabled");
        set_enabled(arg_0, arg_1)
    })
}

pub fn set_enabled(id: String, enabled: Data) -> DataObject {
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

}
