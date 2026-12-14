use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["automation"], || {
        let arg_0: String = o.get_string("automation");
        disarm(arg_0)
    })
}

pub fn disarm(automation: String) -> DataObject {
if !valid_id(&automation) {
    return reply_err(&format!("'{}' is not a valid automation id.", automation));
}
disarm_automation(&automation);
let mut o = DataObject::new();
o.put_string("automation", &automation);
reply_obj(o)

}
