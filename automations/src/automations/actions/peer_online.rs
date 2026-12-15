use ndata::dataobject::DataObject;
use crate::automations::engine::files::*;
use crate::automations::actions::browse::flat_ok;
use crate::automations::engine::run::peer_status;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["peer"], || {
        let arg_0: String = o.get_string("peer");
        peer_online(arg_0)
    })
}

pub fn peer_online(peer: String) -> DataObject {
let p = peer.trim().to_string();
if p.is_empty() {
    return reply_err("Pick the machine to check.");
}
match peer_status(&p) {
    Some((name, connected)) => {
        let mut o = DataObject::new();
        o.put_string("name", if name.is_empty() { &p } else { &name });
        o.put_boolean("online", connected);
        o.put_boolean("offline", !connected);
        flat_ok(o)
    }
    None => reply_err(&format!("{} isn't one of your machines.", p)),
}

}
