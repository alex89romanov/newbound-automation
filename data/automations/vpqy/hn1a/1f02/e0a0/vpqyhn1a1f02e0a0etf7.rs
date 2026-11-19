if !valid_id(&automation) {
    return reply_err(&format!("'{}' is not a valid automation id.", automation));
}
disarm_automation(&automation);
let mut o = DataObject::new();
o.put_string("automation", &automation);
reply_obj(o)
