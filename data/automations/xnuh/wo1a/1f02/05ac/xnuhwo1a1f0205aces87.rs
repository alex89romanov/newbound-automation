// A page of a step's full output log (scripts write it).
use std::io::{Read, Seek, SeekFrom};
let (aid, _) = match find_run(&run) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
if !valid_id(&step) {
    return reply_err(&format!("'{}' is not a valid step id.", step));
}
let dir = match run_log_dir(&aid, &run) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let p = dir.join(format!("{}.log", step));
if !p.is_file() {
    return reply_err("This step has no full log (only script steps write one).");
}
let size = std::fs::metadata(&p).map(|m| m.len() as i64).unwrap_or(0);
let offset = opt_int(&offset).unwrap_or(0).clamp(0, size);
let limit = opt_int(&limit).unwrap_or(65536).clamp(1, 1_048_576);
let mut buf = Vec::new();
let res = std::fs::File::open(&p).and_then(|mut f| {
    f.seek(SeekFrom::Start(offset as u64))?;
    f.take(limit as u64).read_to_end(&mut buf)
});
if let Err(e) = res {
    return reply_err(&format!("Could not read the log: {}", e));
}
let mut o = DataObject::new();
o.put_string("text", &String::from_utf8_lossy(&buf));
o.put_int("offset", offset);
o.put_int("next_offset", offset + buf.len() as i64);
o.put_int("size", size);
o.put_boolean("eof", offset + buf.len() as i64 >= size);
reply_obj(o)
