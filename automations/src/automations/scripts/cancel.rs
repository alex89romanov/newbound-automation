use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::scripts::run::*;

// automations.scripts.cancel (2-SCRIPTS S4): kill a running script step's
// whole process tree. The engine calls cancel_step / cancel_run directly;
// this is the same through a command.

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["run_id", "step_id"], || {
        let arg_0: String = o.get_string("run_id");
        let arg_1: Data = o.get_property("step_id");
        cancel(arg_0, arg_1)
    })
}

pub fn cancel(run_id: String, step_id: Data) -> DataObject {
if !valid_id(&run_id) {
    return reply_err("run_id must be an id (letters, digits, _ and - only).");
}
let n = match text_param(&step_id) {
    Some(s) if !s.is_empty() => {
        if !valid_id(&s) {
            return reply_err("step_id must be an id (letters, digits, _ and - only).");
        }
        if cancel_step(&run_id, &s) { 1 } else { 0 }
    }
    _ => cancel_run(&run_id),
};
let mut o = DataObject::new();
o.put_string("status", "ok");
o.put_int("cancelled", n as i64);
o

}
