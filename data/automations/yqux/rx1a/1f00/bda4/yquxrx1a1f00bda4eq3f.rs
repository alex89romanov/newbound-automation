match load_automation(&id) {
    Ok(r) => reply_obj(public_record(&r)),
    Err(e) => reply_err(&e),
}
