let mut checks = DataArray::new();
let mut all_ok = true;
for (name, ok) in self_checks() {
    all_ok &= ok;
    let mut c = DataObject::new();
    c.put_string("check", &name);
    c.put_string("level", if ok { "ok" } else { "fail" });
    checks.push_object(c);
}
let mut o = DataObject::new();
o.put_boolean("all_ok", all_ok);
o.put_array("checks", checks);
flat_ok(o)
