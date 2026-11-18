let n = match &ms { Data::DInt(i) => *i, Data::DString(s) => s.parse().unwrap_or(0), _ => 0 }.clamp(0, 600_000);
std::thread::sleep(std::time::Duration::from_millis(n as u64));
let mut o = DataObject::new();
o.put_int("slept", n);
reply_obj(o)
