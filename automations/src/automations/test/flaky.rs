use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["key", "fail_times"], || {
        let arg_0: Data = o.get_property("key");
        let arg_1: Data = o.get_property("fail_times");
        flaky(arg_0, arg_1)
    })
}

pub fn flaky(key: Data, fail_times: Data) -> DataObject {
// Fails the first `fail_times` calls with the same key, then succeeds.
let n = match &fail_times { Data::DInt(i) => *i, Data::DString(s) => s.parse().unwrap_or(0), _ => 0 };
let k = match &key { Data::DString(s) => s.clone(), _ => String::new() };
let mut counts = engine_state("test_flaky");
let seen = counts.try_get_int(&k).unwrap_or(0) + 1;
counts.put_int(&k, seen);
if seen <= n {
    return reply_err(&format!("Failing on purpose ({} of {}).", seen, n));
}
let mut o = DataObject::new();
o.put_int("calls", seen);
reply_obj(o)

}
