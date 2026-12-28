// The Run button (AUT-1 D6): one command for the editor, the list and Run up to here.
let ex = match object_param(&example, "The example") {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
start_button_run(&id, ex, &until, flag(&watching), false, &nn_sessionid)
