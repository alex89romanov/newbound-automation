use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::start_run;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id", "data", "nn_sessionid"], || {
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("data");
        let arg_2: String = o.get_string("nn_sessionid");
        run_now(arg_0, arg_1, arg_2)
    })
}

pub fn run_now(id: String, data: Data, nn_sessionid: String) -> DataObject {
// Runs an automation now, whatever its trigger (trigger.kind = manual).
let d = match &data {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => DataObject::new(),
    _ => return reply_err("data must be a JSON object."),
};
let mut t = DataObject::new();
t.put_string("kind", "manual");
t.put_object("data", d);
let mut by = session_user(&nn_sessionid);
if by.is_empty() {
    by = "admin".to_string();
}
match start_run(&id, t, &by, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
