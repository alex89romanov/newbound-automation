// Starts the automations watching app/event whose match fits the data.
let d = match &data {
    Data::DObject(r) => DataObject::get(*r),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    _ => DataObject::new(),
};
let mut runs = ndata::dataarray::DataArray::new();
for r in dispatch_event(&app, &event, &d) {
    runs.push_string(&r);
}
let mut o = DataObject::new();
o.put_array("runs", runs);
reply_obj(o)
