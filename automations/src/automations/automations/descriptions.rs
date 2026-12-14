use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        descriptions()
    })
}

pub fn descriptions() -> DataObject {
let mut a = DataArray::new();
for r in all_automations() {
    let mut o = DataObject::new();
    o.put_string("id", &r.try_get_string("id").unwrap_or_default());
    o.put_string("description", &r.try_get_string("description").unwrap_or_default());
    a.push_object(o);
}
reply_list(a)

}
