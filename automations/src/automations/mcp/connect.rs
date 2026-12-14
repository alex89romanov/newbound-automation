use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::{json, Value};

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id"], || {
        let arg_0: String = o.get_string("id");
        connect(arg_0)
    })
}

pub fn connect(id: String) -> DataObject {
let def = match server_def(&id) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let info = match crate::automations::mcp::client::connect(&def) {
    Ok(i) => i,
    Err(e) => return mcp_reply_err(&e),
};
let si = info.get("serverInfo").cloned().unwrap_or(Value::Null);
let st = status(&def);
let mut v = json!({
    "id": id,
    "connected": true,
    "server_name": si.get("name").cloned().unwrap_or(json!("")),
    "server_title": si.get("title").cloned().unwrap_or(Value::Null),
    "server_version": si.get("version").cloned().unwrap_or(json!("")),
    "protocol_version": info.get("protocolVersion").cloned().unwrap_or(json!("")),
    "capabilities": info.get("capabilities").cloned().unwrap_or(json!({})),
    "instructions": info.get("instructions").cloned().unwrap_or(Value::Null),
    "process_id": st.get("process_id").cloned().unwrap_or(Value::Null),
});
if def.transport == "stdio" {
    v["warning"] = json!(STDIO_WARNING);
}
let mut o = DataObject::new();
if let Value::Object(m) = v {
    for (k, x) in m.iter() {
        put_json(&mut o, k, x);
    }
}
flat_ok(o)

}
