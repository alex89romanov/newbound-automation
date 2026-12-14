use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["msg"], || {
        let arg_0: Data = o.get_property("msg");
        fail(arg_0)
    })
}

pub fn fail(msg: Data) -> DataObject {
let m = match &msg { Data::DString(s) if !s.is_empty() => s.clone(), _ => "This test step always fails.".to_string() };
reply_err(&m)

}
