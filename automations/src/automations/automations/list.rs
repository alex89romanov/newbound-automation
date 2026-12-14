use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::engine::files::*;
use crate::automations::automations::save::summary;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        list()
    })
}

pub fn list() -> DataObject {
let mut a = DataArray::new();
for r in all_automations() {
    a.push_object(summary(&r));
}
reply_list(a)

}
