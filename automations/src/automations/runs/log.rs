use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

fn opt_int(d: &Data) -> Option<i64> {
    match d {
        Data::DInt(i) => Some(*i),
        Data::DFloat(f) => Some(*f as i64),
        Data::DString(s) => s.trim().parse().ok(),
        _ => None,
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["run", "step", "offset", "limit"] {
        if !o.has(p) {
            let mut e = DataObject::new();
            e.put_string("status", "err");
            e.put_string("msg", &format!("missing required parameter: {}", p));
            let mut result_obj = DataObject::new();
            result_obj.put_object("a", e);
            return result_obj;
        }
    }
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        let arg_0: String = o.get_string("run");
        let arg_1: String = o.get_string("step");
        let arg_2: Data = o.get_property("offset");
        let arg_3: Data = o.get_property("limit");
        log(arg_0, arg_1, arg_2, arg_3)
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

pub fn log(run: String, step: String, offset: Data, limit: Data) -> DataObject {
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

}
