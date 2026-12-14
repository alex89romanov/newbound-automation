use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::vault::core::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        test_vault()
    })
}

pub fn test_vault() -> DataObject {
// The same shape as every in-store test_* command (engine.files helpers):
// {status, all_ok, fails, checks: [{check, level: ok | fail, detail}]}.
let mut checks = DataArray::new();
for (name, ok) in self_checks() {
    crate::automations::engine::files::check_item(&mut checks, &name, ok, "");
}
crate::automations::engine::files::checks_reply(checks)

}
