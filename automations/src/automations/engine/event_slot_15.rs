use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        event_slot_15()
    })
}

pub fn event_slot_15() -> DataObject {
// The engine points this command's registry entry at a handler that gets
// the event data (engine.arm, "Events"). This body runs only if the
// library was reloaded since the slots were last armed: re-arm them.
let _ = rearm_events();
eprintln!("automations: an app event reached an un-armed listener slot and was missed; the slots are armed again");
reply_err("This event listener slot was not armed; the event was missed.")

}
