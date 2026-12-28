// Old name of automations.run, kept for one version (AUT-1 D6): a run with
// kind "manual" and data as trigger.data, whatever the automation's trigger.
let d = match object_param(&data, "data") {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
start_button_run(&id, d, &Data::DNull, false, true, &nn_sessionid)
