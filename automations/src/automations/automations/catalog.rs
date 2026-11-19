use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use flowlang::datastore::DataStore;
use crate::automations::engine::files::*;

// What the editor can offer on this instance, read from the store and the
// running system, never hard-coded.

fn obj(store: &DataStore, lib: &str, id: &str) -> Option<DataObject> {
    if id.is_empty() || !store.exists(lib, id) {
        return None;
    }
    store.get_data(lib, id).try_get_object("data").ok()
}

/// (name, id) of every control of a library, from its controls index.
pub fn controls_of(store: &DataStore, lib: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(d) = obj(store, lib, "controls") {
        if let Ok(list) = d.try_get_array("list") {
            for c in list.objects() {
                if let Data::DObject(_) = c {
                    let c = c.object();
                    out.push((c.try_get_string("name").unwrap_or_default(), c.try_get_string("id").unwrap_or_default()));
                }
            }
        }
    }
    out
}

/// (name, command record id) of every command on a control.
pub fn commands_of(store: &DataStore, lib: &str, ctl_id: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(d) = obj(store, lib, ctl_id) {
        if let Ok(list) = d.try_get_array("cmd") {
            for c in list.objects() {
                if let Data::DObject(_) = c {
                    let c = c.object();
                    out.push((c.try_get_string("name").unwrap_or_default(), c.try_get_string("id").unwrap_or_default()));
                }
            }
        }
    }
    out
}

/// True when lib.ctl.cmd exists in the store.
pub fn has_command(lib: &str, ctl: &str, cmd: &str) -> bool {
    let store = DataStore::new();
    controls_of(&store, lib).iter()
        .filter(|(n, _)| n == ctl)
        .any(|(_, id)| commands_of(&store, lib, id).iter().any(|(n, _)| n == cmd))
}

/// Libraries in the store that have controls, sorted.
pub fn libraries() -> Vec<String> {
    let store = DataStore::new();
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&store.root) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if e.path().is_dir() && store.exists(&name, "controls") {
                out.push(name);
            }
        }
    }
    out.sort();
    out
}

/// The (app, event) pairs named by fire_event("app", "event", ...) calls in
/// a piece of source. Only literal names are found.
pub fn fired_events(src: &str) -> Vec<(String, String)> {
    fn lit(s: &str) -> Option<(String, &str)> {
        let s = s.trim_start();
        let s = s.strip_prefix('"')?;
        let end = s.find('"')?;
        Some((s[..end].to_string(), &s[end + 1..]))
    }
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(i) = rest.find("fire_event(") {
        rest = &rest[i + "fire_event(".len()..];
        if let Some((app, r)) = lit(rest) {
            if let Some(r) = r.trim_start().strip_prefix(',') {
                if let Some((ev, _)) = lit(r) {
                    if !app.is_empty() && !ev.is_empty() && !out.contains(&(app.clone(), ev.clone())) {
                        out.push((app.clone(), ev));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_literal_fire_event_calls() {
        let src = r#"
            fire_event("camera", "motion_begin", d.clone());
            flowlang::appserver::fire_event( "automations" ,"run", o);
            fire_event(app, "dynamic", o);
            fire_event("camera", "motion_begin", d);
        "#;
        assert_eq!(fired_events(src), vec![
            ("camera".to_string(), "motion_begin".to_string()),
            ("automations".to_string(), "run".to_string()),
        ]);
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["nn_sessionid"] {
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
        let arg_0: String = o.get_string("nn_sessionid");
        catalog(arg_0)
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

pub fn catalog(nn_sessionid: String) -> DataObject {
let store = DataStore::new();
let mut data = DataObject::new();

// Trigger kinds.
let mut triggers = DataArray::new();
for (kind, label, desc) in [
    ("manual", "Manual", "Runs only when someone clicks Run now."),
    ("schedule", "Schedule", "Runs every N minutes, hours, days or weeks, or on a cron line (local time)."),
    ("event", "App event", "Runs when an app on this instance fires an event."),
    ("webhook", "Webhook", "Runs when another program calls this automation's URL with its token."),
] {
    let mut t = DataObject::new();
    t.put_string("kind", kind);
    t.put_string("label", label);
    t.put_string("description", desc);
    triggers.push_object(t);
}
data.put_array("triggers", triggers);

// Step kinds: script, http and mcp only once their controls have the
// command the engine calls.
let mut steps = DataArray::new();
for (kind, label, needs) in [
    ("command", "Command", None),
    ("script", "Script", Some(("scripts", "run"))),
    ("http", "HTTP request", Some(("http", "request"))),
    ("mcp", "MCP tool", Some(("mcp", "call"))),
    ("condition", "Condition", None),
] {
    let mut s = DataObject::new();
    s.put_string("kind", kind);
    s.put_string("label", label);
    let available = match needs {
        None => true,
        Some((ctl, cmd)) => has_command("automations", ctl, cmd),
    };
    s.put_boolean("available", available);
    if !available {
        s.put_string("note", "Not available on this instance yet.");
    }
    steps.push_object(s);
}
data.put_array("steps", steps);

// Commands a command step can call, and the events apps fire (found by
// reading every Rust command's source for literal fire_event calls).
let mut commands = DataArray::new();
let mut fired: Vec<(String, String)> = Vec::new();
for lib in libraries() {
    for (ctl, ctl_id) in controls_of(&store, &lib) {
        for (cmd, cmd_id) in commands_of(&store, &lib, &ctl_id) {
            let Some(cdoc) = obj(&store, &lib, &cmd_id) else { continue };
            let lang = cdoc.try_get_string("type").unwrap_or_else(|_| "rust".to_string());
            let impl_id = cdoc.try_get_string(&lang).unwrap_or_default();
            let idoc = obj(&store, &lib, &impl_id).unwrap_or_else(DataObject::new);
            let mut c = DataObject::new();
            c.put_string("lib", &lib);
            c.put_string("ctl", &ctl);
            c.put_string("cmd", &cmd);
            c.put_string("lang", &lang);
            let desc = idoc.try_get_string("desc").ok()
                .filter(|d| !d.is_empty())
                .or_else(|| cdoc.try_get_string("desc").ok())
                .unwrap_or_default();
            c.put_string("desc", &desc);
            let mut params = DataArray::new();
            if let Ok(ps) = idoc.try_get_array("params") {
                for p in ps.objects() {
                    if let Data::DObject(_) = p {
                        let p = p.object();
                        let name = p.try_get_string("name").unwrap_or_default();
                        // The platform fills these in; a step never sets them.
                        if name == "nn_sessionid" {
                            continue;
                        }
                        let mut q = DataObject::new();
                        q.put_string("name", &name);
                        q.put_string("type", &p.try_get_string("type").unwrap_or_default());
                        params.push_object(q);
                    }
                }
            }
            c.put_array("params", params);
            c.put_string("returntype", &idoc.try_get_string("returntype").unwrap_or_default());
            commands.push_object(c);
            if lang == "rust" {
                if let Ok(src) = idoc.try_get_string("rs") {
                    for pair in fired_events(&src) {
                        if !fired.contains(&pair) {
                            fired.push(pair);
                        }
                    }
                }
            }
        }
    }
}
data.put_array("commands", commands);

let mut events = DataArray::new();
let mut seen: Vec<(String, String)> = Vec::new();
for (app, ev) in &fired {
    let mut e = DataObject::new();
    e.put_string("app", app);
    e.put_string("event", ev);
    e.put_string("source", "store");
    events.push_object(e);
    seen.push((app.clone(), ev.clone()));
}
// Events something on this instance already listens for.
let globals = DataStore::globals();
if globals.has("system") {
    let system = globals.get_object("system");
    if system.has("events") {
        for (app, evs) in system.get_object("events").objects() {
            if let Data::DObject(_) = evs {
                for ev in evs.object().get_keys() {
                    if !seen.contains(&(app.clone(), ev.clone())) {
                        let mut e = DataObject::new();
                        e.put_string("app", &app);
                        e.put_string("event", &ev);
                        e.put_string("source", "listener");
                        events.push_object(e);
                        seen.push((app.clone(), ev));
                    }
                }
            }
        }
    }
}
data.put_array("events", events);
data.put_string("events_note", "Found by reading every Rust command in the store for fire_event(\"app\", \"event\", ...) with literal names, plus the events something on this instance already listens for. An app that builds event names at run time is not listed; type its app and event names by hand.");

// Peers a step can run on: the paired devices, when the Peers app runs here.
let mut peers = DataArray::new();
let mut peer_running = false;
if globals.has("system") {
    let system = globals.get_object("system");
    if system.has("apps") && system.get_object("apps").has("peer") && system.has("users") {
        peer_running = true;
        for (uid, u) in system.get_object("users").objects() {
            if uid.len() == 36 {
                if let Data::DObject(_) = u {
                    let u = u.object();
                    let mut p = DataObject::new();
                    p.put_string("id", &uid);
                    p.put_string("name", &u.try_get_string("displayname").unwrap_or_else(|_| uid.clone()));
                    peers.push_object(p);
                }
            }
        }
    }
}
data.put_array("peers", peers);
if !peer_running {
    data.put_string("peers_note", "The Peers app isn't running on this instance, so steps can only run here.");
}
let _ = &nn_sessionid;
reply_obj(data)

}
