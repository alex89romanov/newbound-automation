use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::run::cancel_run;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["run"], || {
        let arg_0: String = o.get_string("run");
        cancel(arg_0)
    })
}

pub fn cancel(run: String) -> DataObject {
match cancel_run(&run) {
    Ok(msg) => {
        let mut o = DataObject::new();
        o.put_string("run", &run);
        o.put_string("result", &msg);
        reply_obj(o)
    }
    Err(e) => reply_err(&e),
}

}
