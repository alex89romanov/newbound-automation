use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::Value;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["server", "refresh"], || {
        let arg_0: String = o.get_string("server");
        let arg_1: Data = o.get_property("refresh");
        tools(arg_0, arg_1)
    })
}

pub fn tools(server: String, refresh: Data) -> DataObject {
let def = match server_def(&server) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let (list, cached) = match crate::automations::mcp::client::tools(&def, flag(&refresh)) {
    Ok(x) => x,
    Err(e) => return mcp_reply_err(&e),
};
let mut o = DataObject::new();
o.put_string("server", &server);
o.put_boolean("cached", cached);
put_json(&mut o, "tools", &Value::Array(list));
flat_ok(o)

}
