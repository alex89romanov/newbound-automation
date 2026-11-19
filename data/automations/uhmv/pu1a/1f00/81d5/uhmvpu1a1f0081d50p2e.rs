let mut o = DataObject::new();
let r = root();
o.put_string("root", &r.display().to_string());
o.put_boolean("exists", r.is_dir());
o.put_int("automations", all_automations().len() as i64);
reply_obj(o)