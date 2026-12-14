use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        init()
    })
}

pub fn init() -> DataObject {
// Library start (a store timer on this control, start 0, no repeat).
let (orphans, armed) = boot();
eprintln!("automations: started; {} interrupted run(s) marked failed, {} automation(s) armed", orphans, armed);
let mut o = DataObject::new();
o.put_int("interrupted_runs", orphans);
o.put_int("armed", armed);
reply_obj(o)

}
