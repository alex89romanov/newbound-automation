use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::vault::core::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["name", "force"], || {
        let arg_0: String = o.get_string("name");
        let arg_1: Data = o.get_property("force");
        delete(arg_0, arg_1)
    })
}

pub fn delete(name: String, force: Data) -> DataObject {
let name = name.trim().to_string();
if !valid_name(&name) {
    return reply_err(NAME_RULE);
}
let uses = usage();
let users = uses.get(&name).cloned().unwrap_or_default();
if !users.is_empty() && !flag(&force) {
    let mut who: Vec<String> = Vec::new();
    for u in &users {
        let n = u.try_get_string("name").unwrap_or_default();
        if u.has("automation") {
            who.push(format!("automation \"{}\" (step {})", n, u.try_get_string("step").unwrap_or_default()));
        } else {
            who.push(format!("MCP server \"{}\" ({})", n, u.try_get_string("field").unwrap_or_default()));
        }
    }
    let mut e = reply_err(&format!("{} is used by {}. Change those first, or delete it anyway with force.", name, who.join(", ")));
    e.put_array("used_by", uses_array(Some(&users)));
    return e;
}
let res = {
    let _g = lock();
    match root_dir() {
        Ok(d) => delete_in(&d, &os_keychain(), &name),
        Err(e) => Err(e),
    }
};
match res {
    Ok(true) => {
        let mut o = DataObject::new();
        o.put_string("name", &name);
        o.put_boolean("deleted", true);
        o.put_array("was_used_by", uses_array(Some(&users)));
        flat_ok(o)
    }
    Ok(false) => reply_err(&format!("There is no secret named {} in the vault.", name)),
    Err(e) => reply_err(&e),
}

}
