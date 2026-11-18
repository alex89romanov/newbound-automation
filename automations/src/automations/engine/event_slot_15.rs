use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        event_slot_15()
    }));
    match ax {
        Ok(ax) => {
            let mut result_obj = DataObject::new();
    result_obj.put_object("a", ax);
            result_obj
        }
        Err(err) => {
            let mut err_obj = DataObject::new();
            err_obj.put_string("status", "err");

            let msg = if let Some(s) = err.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = err.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic occurred".to_string()
            };

            err_obj.put_string("msg", &msg);
            // Wrapped in the same `a` envelope a successful return uses.
            // Unwrapped, callers that unpack the envelope (newbound's
            // format_result, for one) report an opaque 500 — "Not an object:
            // DString(\"err\")" — instead of this message.
            let mut result_obj = DataObject::new();
            result_obj.put_object("a", err_obj);
            result_obj
        }
    }
}

pub fn event_slot_15() -> DataObject {
// The engine points this command's registry entry at a handler that gets
// the event data (engine.arm, "Events"). This body runs only if the
// library was reloaded since the slots were last armed: re-arm them.
let _ = rearm_events();
eprintln!("automations: an app event reached an un-armed listener slot and was missed; the slots are armed again");
reply_err("This event listener slot was not armed; the event was missed.")

}
