// Checks an automation without saving it: its shape (as save normalizes
// it) and everything validate() looks at on this instance.
let input = match automation {
    Data::DObject(r) => DataObject::get(r),
    Data::DString(s) => match DataObject::try_from_string(&s) {
        Ok(o) => o,
        Err(_) => return reply_err("The automation is not valid JSON."),
    },
    _ => return reply_err("Send the automation to check."),
};
let mut problems = DataArray::new();
match crate::automations::automations::save::normalize(&input, None, "check", now_ms(), false) {
    Err(e) => problems.push_string(&e),
    Ok((mut rec, _)) => {
        // Keep the id it was sent with, so on_failure and self-references
        // are judged against the real automation.
        if let Ok(id) = input.try_get_string("id") {
            if valid_id(&id) {
                rec.put_string("id", &id);
            }
        }
        for p in validate(&rec, &view_of_instance(), &cron_check) {
            problems.push_string(&p);
        }
    }
}
let mut o = DataObject::new();
o.put_boolean("valid", problems.len() == 0);
o.put_array("problems", problems);
reply_obj(o)
