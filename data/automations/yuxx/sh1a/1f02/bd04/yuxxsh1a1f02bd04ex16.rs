let name = name.trim().to_string();
if !valid_name(&name) {
    return reply_err(NAME_RULE);
}
let uses = usage();
let mut o = DataObject::new();
o.put_string("name", &name);
o.put_boolean("exists", exists_in(&root(), &name));
o.put_array("used_by", uses_array(uses.get(&name)));
flat_ok(o)
