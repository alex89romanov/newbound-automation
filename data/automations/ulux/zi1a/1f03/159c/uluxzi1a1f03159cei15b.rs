// Test event source: fires automations_test/ping with the given data.
let d = match &data {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    _ => DataObject::new(),
};
flowlang::appserver::fire_event("automations_test", "ping", d);
reply_obj(DataObject::new())
