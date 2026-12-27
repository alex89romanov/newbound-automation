use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::run::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["run", "nn_sessionid"], || {
        let arg_0: String = o.get_string("run");
        let arg_1: String = o.get_string("nn_sessionid");
        retry(arg_0, arg_1)
    })
}

pub fn retry(run: String, nn_sessionid: String) -> DataObject {
// A new run with the same trigger, started by the caller, linked by retry_of.
let (aid, old) = match find_run(&run) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
// Nobody is guessed when the session can't be found (AUT-1 D7).
let by = session_user(&nn_sessionid);
let trigger = old.try_get_object("trigger").map(|t| t.deep_copy()).unwrap_or_else(|_| DataObject::new());
let mut trigger = trigger;
trigger.put_int("at", now_ms());
// A run from before AUT-1 said test: true; the new one says what it means.
if trigger.try_get_boolean("test").unwrap_or(false) {
    trigger.remove_property("test");
    trigger.put_boolean("by_button", true);
    trigger.put_boolean("watching", true);
}
match start_run(&aid, trigger, &by, Some(&run), 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
