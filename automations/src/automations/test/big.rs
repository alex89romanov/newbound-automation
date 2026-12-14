use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["bytes"], || {
        let arg_0: Data = o.get_property("bytes");
        big(arg_0)
    })
}

pub fn big(bytes: Data) -> DataObject {
let n = match &bytes { Data::DInt(i) => *i, Data::DString(s) => s.parse().unwrap_or(0), _ => 0 }.clamp(0, 8_000_000);
let mut o = DataObject::new();
o.put_string("text", &"x".repeat(n as usize));
reply_obj(o)

}
