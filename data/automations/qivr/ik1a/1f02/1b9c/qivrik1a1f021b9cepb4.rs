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
