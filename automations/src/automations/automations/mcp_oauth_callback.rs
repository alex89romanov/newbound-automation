use ndata::dataobject::DataObject;
use ndata::data::Data;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["code", "state", "error", "iss", "nn_sessionid"], || {
        let arg_0: Data = o.get_property("code");
        let arg_1: Data = o.get_property("state");
        let arg_2: Data = o.get_property("error");
        let arg_3: Data = o.get_property("iss");
        let arg_4: String = o.get_string("nn_sessionid");
        mcp_oauth_callback(arg_0, arg_1, arg_2, arg_3, arg_4)
    })
}

pub fn mcp_oauth_callback(code: Data, state: Data, error: Data, iss: Data, nn_sessionid: String) -> DataObject {
let text = |d: &Data| match d {
    Data::DString(s) => s.clone(),
    _ => String::new(),
};
let (ok, msg) = crate::automations::mcp::client::oauth_finish(&text(&code), &text(&state), &text(&error), &text(&iss), &nn_sessionid);
crate::automations::mcp::client::oauth_page(ok, &msg)

}
