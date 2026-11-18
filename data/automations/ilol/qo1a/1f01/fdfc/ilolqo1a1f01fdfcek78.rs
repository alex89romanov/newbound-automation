match cancel_run(&run) {
    Ok(msg) => {
        let mut o = DataObject::new();
        o.put_string("run", &run);
        o.put_string("result", &msg);
        reply_obj(o)
    }
    Err(e) => reply_err(&e),
}
