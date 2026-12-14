use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::vault::core::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["name", "kind", "value", "note", "nn_sessionid"], || {
        let arg_0: String = o.get_string("name");
        let arg_1: String = o.get_string("kind");
        let arg_2: String = o.get_string("value");
        let arg_3: Data = o.get_property("note");
        let arg_4: String = o.get_string("nn_sessionid");
        set(arg_0, arg_1, arg_2, arg_3, arg_4)
    })
}

pub fn set(name: String, kind: String, value: String, note: Data, nn_sessionid: String) -> DataObject {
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

}
