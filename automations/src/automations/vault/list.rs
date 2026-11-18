use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::engine::files::*;
use crate::automations::vault::core::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        list()
    }));
    match ax {
        Ok(ax) => {
            let mut result_obj = DataObject::new();
    result_obj.put_object("a", ax);
            result_obj
        }
        Err(err) => {
            let mut err_obj = DataObject::new();
            err_obj.put_string("status", "err");

            let msg = if let Some(s) = err.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = err.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic occurred".to_string()
            };

            err_obj.put_string("msg", &msg);
            // Wrapped in the same `a` envelope a successful return uses.
            // Unwrapped, callers that unpack the envelope (newbound's
            // format_result, for one) report an opaque 500 — "Not an object:
            // DString(\"err\")" — instead of this message.
            let mut result_obj = DataObject::new();
            result_obj.put_object("a", err_obj);
            result_obj
        }
    }
}

pub fn list() -> DataObject {
let res = {
    let _g = lock();
    match root_dir() {
        Ok(d) => list_in(&d, &os_keychain()),
        Err(e) => Err(e),
    }
};
let (key_store, entries) = match res {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
let uses = usage();
let mut a = DataArray::new();
for mut e in entries {
    let n = e.try_get_string("name").unwrap_or_default();
    e.put_array("used_by", uses_array(uses.get(&n)));
    a.push_object(e);
}
let mut o = DataObject::new();
o.put_string("key_store", &key_store);
o.put_string("key_store_note", match key_store.as_str() {
    "keychain" => "The vault key is in this computer's keychain.",
    "file" => "The vault key is in runtime/automations/vault.key (readable only by this account).",
    _ => "No secrets yet. The key is made when the first secret is saved.",
});
o.put_array("entries", a);
flat_ok(o)

}
