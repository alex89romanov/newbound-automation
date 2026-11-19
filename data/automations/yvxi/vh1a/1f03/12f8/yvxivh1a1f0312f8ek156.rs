// The engine points this command's registry entry at a handler that gets
// the event data (engine.arm, "Events"). This body runs only if the
// library was reloaded since the slots were last armed: re-arm them.
let _ = rearm_events();
eprintln!("automations: an app event reached an un-armed listener slot and was missed; the slots are armed again");
reply_err("This event listener slot was not armed; the event was missed.")
