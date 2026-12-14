use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["run"], || {
        let arg_0: String = o.get_string("run");
        get(arg_0)
    })
}

pub fn get(run: String) -> DataObject {
match find_run(&run) {
    Ok((_, r)) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
