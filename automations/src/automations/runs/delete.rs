use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["run"], || {
        let arg_0: String = o.get_string("run");
        delete(arg_0)
    })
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
