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
