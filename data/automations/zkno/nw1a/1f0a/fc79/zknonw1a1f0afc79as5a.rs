let trig = match trigger {
    Data::DObject(_) => trigger.object(),
    Data::DString(s) if s.trim_start().starts_with('{') => DataObject::from_string(&s),
    _ => return reply_err("Give the trigger to preview."),
};
if trig.try_get_string("kind").unwrap_or_default() != "schedule" {
    return reply_err("Only a schedule trigger has fire times.");
}
let now = now_ms();
let anchor = match updated {
    Data::DInt(i) if i > 0 => i,
    Data::DFloat(f) if f > 0.0 => f as i64,
    Data::DString(s) => s.trim().parse::<i64>().unwrap_or(now),
    _ => now,
};
let n = match count {
    Data::DInt(i) => i,
    Data::DString(s) => s.trim().parse::<i64>().unwrap_or(3),
    _ => 3,
}.clamp(1, 10) as usize;
match preview_times(&trig, anchor, now, n) {
    Ok(v) => {
        let mut times = DataArray::new();
        for t in v { times.push_int(t); }
        let mut d = DataObject::new();
        d.put_array("times", times);
        reply_obj(d)
    }
    Err(e) => reply_err(&e),
}
