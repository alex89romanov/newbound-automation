match find_run(&run) {
    Ok((_, mut r)) => {
        // Read-time additions for the page; the stored record is unchanged.
        r.put_string("label", &run_label(&r));
        add_who(&mut r, &session_user(&nn_sessionid));
        reply_obj(r)
    }
    Err(e) => reply_err(&e),
}
