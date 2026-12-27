use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::run::{run_label, add_who};

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["run", "nn_sessionid"], || {
        let arg_0: String = o.get_string("run");
        let arg_1: String = o.get_string("nn_sessionid");
        get(arg_0, arg_1)
    })
}

pub fn get(run: String, nn_sessionid: String) -> DataObject {
match find_run(&run) {
    Ok((_, mut r)) => {
        // Read-time additions for the page; the stored record is unchanged.
        r.put_string("label", &run_label(&r));
        add_who(&mut r, &session_user(&nn_sessionid));
        reply_obj(r)
    }
    Err(e) => reply_err(&e),
}

}
