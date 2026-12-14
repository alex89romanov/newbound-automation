use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["keep_runs"], || {
        let arg_0: Data = o.get_property("keep_runs");
        settings(arg_0)
    })
}

pub fn settings(keep_runs: Data) -> DataObject {
// keep_runs null = read; a number 1-10000 = set.
let mut s = crate::automations::engine::files::settings();
match &keep_runs {
    Data::DNull => {}
    d => {
        let n = match d {
            Data::DInt(i) => *i,
            Data::DFloat(f) => *f as i64,
            Data::DString(t) => match t.trim().parse::<i64>() { Ok(n) => n, Err(_) => return reply_err("keep_runs must be a whole number.") },
            _ => return reply_err("keep_runs must be a whole number."),
        };
        if !(1..=10000).contains(&n) {
            return reply_err("keep_runs must be between 1 and 10000.");
        }
        s.put_int("keep_runs", n);
        if let Err(e) = store_settings(&s) {
            return reply_err(&e);
        }
    }
}
reply_obj(s)

}
