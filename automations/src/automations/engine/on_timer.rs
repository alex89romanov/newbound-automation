use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;
use crate::automations::engine::run::start_run;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["automation", "at"], || {
        let arg_0: String = o.get_string("automation");
        let arg_1: i64 = o.get_int("at");
        on_timer(arg_0, arg_1)
    })
}

pub fn on_timer(automation: String, at: i64) -> DataObject {
// A schedule's timer fired: run it, then arm the next fire. A timer that
// was replaced (the automation was saved or turned off since) does nothing.
if next_run_of(&automation) != Some(at) {
    return reply_obj(DataObject::new());
}
engine_state("schedule").remove_property(&automation);
let rec = match load_automation(&automation) {
    Ok(r) => r,
    Err(_) => return reply_obj(DataObject::new()),
};
let is_schedule = rec.try_get_object("trigger").ok()
    .map(|t| t.try_get_string("kind").unwrap_or_default() == "schedule").unwrap_or(false);
if !rec.try_get_boolean("enabled").unwrap_or(false) || !is_schedule {
    return reply_obj(DataObject::new());
}
let mut t = DataObject::new();
t.put_string("kind", "schedule");
t.put_int("at", at);
t.put_object("data", DataObject::new());
let mut o = DataObject::new();
match start_run(&automation, t, "schedule", None, 0) {
    Ok(r) => o.put_string("run", &r.try_get_string("id").unwrap_or_default()),
    Err(e) => eprintln!("automations: schedule of {} could not start: {}", automation, e),
}
if let Err(e) = arm_automation(&rec) {
    eprintln!("automations: could not arm the next fire of {}: {}", automation, e);
}
reply_obj(o)

}
