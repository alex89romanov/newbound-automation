let p = match automation_path(&id) {
    Ok(p) => p,
    Err(e) => return reply_err(&e),
};
if !p.is_file() {
    return reply_err(&format!("There is no automation with id {}.", id));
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
