use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::automations::save::public_record;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id"], || {
        let arg_0: String = o.get_string("id");
        get(arg_0)
    })
}

pub fn get(id: String) -> DataObject {
match load_automation(&id) {
    Ok(r) => reply_obj(public_record(&r)),
    Err(e) => reply_err(&e),
}

}
