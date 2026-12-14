use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::{json, Value};

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id"], || {
        let arg_0: String = o.get_string("id");
        remove_server(arg_0)
    })
}

pub fn remove_server(id: String) -> DataObject {
let _g = defs_lock();
let mut all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
if !valid_id(&id) || !all.has(&id) {
    return reply_err(&format!("There is no MCP server with id {}.", id));
}
stop(&id);
let was_oauth = ServerDef::from_record(&id, &all.get_object(&id)).auth_kind == "oauth";
all.remove_property(&id);
if let Err(e) = save_servers(&all) {
    return reply_err(&e);
}
if was_oauth {
    oauth_forget(&id);
}
if let Ok(d) = mcp_dir() {
    let _ = std::fs::remove_file(d.join(format!("{}.log", id)));
    let _ = std::fs::remove_file(d.join(format!("{}.log.1", id)));
}
let mut users: Vec<Value> = Vec::new();
for a in all_automations() {
    let v = a.to_json();
    for s in v.get("steps").and_then(|s| s.as_array()).cloned().unwrap_or_default() {
        if s.get("kind").and_then(|k| k.as_str()) == Some("mcp")
            && s.get("params").and_then(|p| p.get("server")).and_then(|x| x.as_str()) == Some(id.as_str()) {
            users.push(json!({"automation": v.get("id"), "name": v.get("name"), "step": s.get("id")}));
        }
    }
}
let mut o = DataObject::new();
o.put_string("id", &id);
o.put_boolean("removed", true);
put_json(&mut o, "used_by", &Value::Array(users));
flat_ok(o)

}
