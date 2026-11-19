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
