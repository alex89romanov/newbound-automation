use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["value"], || {
        let arg_0: Data = o.get_property("value");
        echo(arg_0)
    })
}

pub fn echo(value: Data) -> DataObject {
let mut o = DataObject::new();
o.set_property("value", value);
reply_obj(o)

}
