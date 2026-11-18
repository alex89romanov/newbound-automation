use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["run"] {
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
        delete(arg_0)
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

pub fn delete(run: String) -> DataObject {
let (aid, r) = match find_run(&run) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
let st = r.try_get_string("status").unwrap_or_default();
if st == "running" || st == "queued" {
    return reply_err("That run hasn't ended. Cancel it first.");
}
let p = match run_path(&aid, &run) { Ok(p) => p, Err(e) => return reply_err(&e) };
if let Err(e) = std::fs::remove_file(&p) {
    return reply_err(&format!("Could not delete the run: {}", e));
}
if let Ok(d) = run_log_dir(&aid, &run) {
    if d.is_dir() {
        let _ = std::fs::remove_dir_all(&d);
    }
}
let mut o = DataObject::new();
o.put_string("run", &run);
reply_obj(o)

}
