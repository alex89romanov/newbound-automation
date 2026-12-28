// Old name of automations.run(id, sample, until, watching: true), kept for
// one version (AUT-1 D6). The run says example, not test.
let ex = match object_param(&sample, "The example") {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
start_button_run(&id, ex, &until, true, false, &nn_sessionid)
