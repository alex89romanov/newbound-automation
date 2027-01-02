use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id", "delete_runs"], || {
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("delete_runs");
        delete(arg_0, arg_1)
    })
}

pub fn delete(id: String, delete_runs: Data) -> DataObject {
let p = match automation_path(&id) {
    Ok(p) => p,
    Err(e) => return reply_err(&e),
};
if !p.is_file() {
    return reply_err(&format!("There is no automation with id {}.", id));
}
// Runs still going stop first (a queued one never starts, a running one
// ends after its current step, a running script at once), so none goes on
// for an automation that is gone, or writes into the history deleted below.
for r in runs_of(&id) {
    let st = r.try_get_string("status").unwrap_or_default();
    if st == "running" || st == "queued" {
        let _ = crate::automations::engine::run::cancel_run(&r.try_get_string("id").unwrap_or_default());
    }
}
// The file goes first: disarming recomputes the event slots from the
// automations on disk, so a deleted one must not be there to count.
if let Err(e) = std::fs::remove_file(&p) {
    return reply_err(&format!("Could not delete the automation: {}", e));
}
crate::automations::engine::arm::disarm_automation(&id);
let mut runs_deleted = false;
if flag(&delete_runs) {
    match runs_path(&id) {
        Ok(rp) => {
            if rp.is_dir() {
                if let Err(e) = std::fs::remove_dir_all(&rp) {
                    return reply_err(&format!("The automation is deleted, but its run history could not be: {}", e));
                }
            }
            runs_deleted = true;
        }
        Err(e) => return reply_err(&e),
    }
}
let mut o = DataObject::new();
o.put_string("id", &id);
o.put_boolean("runs_deleted", runs_deleted);
reply_obj(o)

}
