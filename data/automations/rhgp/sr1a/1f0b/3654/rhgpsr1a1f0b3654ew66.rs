let mut a = DataArray::new();
for r in all_automations() {
    let mut o = DataObject::new();
    o.put_string("id", &r.try_get_string("id").unwrap_or_default());
    o.put_string("description", &r.try_get_string("description").unwrap_or_default());
    a.push_object(o);
}
reply_list(a)
