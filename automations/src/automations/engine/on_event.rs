use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["app", "event", "data"], || {
        let arg_0: String = o.get_string("app");
        let arg_1: String = o.get_string("event");
        let arg_2: Data = o.get_property("data");
        on_event(arg_0, arg_1, arg_2)
    })
}

pub fn on_event(app: String, event: String, data: Data) -> DataObject {
// Starts the automations watching app/event whose match fits the data.
let d = match &data {
    Data::DObject(r) => DataObject::get(*r),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => o,
        Err(_) => return reply_err("data must be a JSON object."),
    },
    _ => DataObject::new(),
};
let mut runs = ndata::dataarray::DataArray::new();
for r in dispatch_event(&app, &event, &d) {
    runs.push_string(&r);
}
let mut o = DataObject::new();
o.put_array("runs", runs);
reply_obj(o)

}
