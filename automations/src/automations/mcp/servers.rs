use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::{json, Value};

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        servers()
    })
}

pub fn servers() -> DataObject {
let all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
let mut list: Vec<Value> = Vec::new();
for id in all.get_keys() {
    let rec = all.get_object(&id);
    let def = ServerDef::from_record(&id, &rec);
    let mut v = rec.to_json();
    v["id"] = json!(id);
    v["status"] = full_status(&def);
    if def.transport == "stdio" {
        v["log"] = json!(format!("runtime/automations/mcp/{}.log", id));
    }
    list.push(v);
}
list.sort_by_key(|v| v.get("added").and_then(|a| a.as_i64()).unwrap_or(0));
let mut o = DataObject::new();
put_json(&mut o, "servers", &Value::Array(list));
flat_ok(o)

}
