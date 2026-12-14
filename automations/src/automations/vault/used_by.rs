use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::vault::core::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["name"], || {
        let arg_0: String = o.get_string("name");
        used_by(arg_0)
    })
}

pub fn used_by(name: String) -> DataObject {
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

}
