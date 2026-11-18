if !valid_id(&run_id) {
    return reply_err("run_id must be an id (letters, digits, _ and - only).");
}
let n = match text_param(&step_id) {
    Some(s) if !s.is_empty() => {
        if !valid_id(&s) {
            return reply_err("step_id must be an id (letters, digits, _ and - only).");
        }
        if cancel_step(&run_id, &s) { 1 } else { 0 }
    }
    _ => cancel_run(&run_id),
};
let mut o = DataObject::new();
o.put_string("status", "ok");
o.put_int("cancelled", n as i64);
o
