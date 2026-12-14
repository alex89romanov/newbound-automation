use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::run::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["automation"], || {
        let arg_0: Data = o.get_property("automation");
        prune(arg_0)
    })
}

pub fn prune(automation: Data) -> DataObject {
// Keeps the newest keep_runs runs of each automation (or of one).
let owners = match &automation {
    Data::DString(s) if !s.is_empty() => {
        if !valid_id(s) {
            return reply_err(&format!("'{}' is not a valid automation id.", s));
        }
        vec![s.clone()]
    }
    _ => run_owners(),
};
let mut removed = 0;
for a in owners {
    match prune_runs(&a) {
        Ok(n) => removed += n,
        Err(e) => return reply_err(&e),
    }
}
let mut o = DataObject::new();
o.put_int("removed", removed);
o.put_int("keep_runs", settings().try_get_int("keep_runs").unwrap_or(DEFAULT_KEEP_RUNS));
reply_obj(o)

}
