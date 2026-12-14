use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["data"], || {
        let arg_0: Data = o.get_property("data");
        ping(arg_0)
    })
}

pub fn ping(data: Data) -> DataObject {
// Test event source: fires automations_test/ping with the given data.
let d = match &data {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    _ => DataObject::new(),
};
flowlang::appserver::fire_event("automations_test", "ping", d);
reply_obj(DataObject::new())

}
