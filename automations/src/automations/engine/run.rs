use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use flowlang::datastore::DataStore;
use std::time::Duration;
use crate::automations::engine::files::*;
use crate::automations::engine::check::{call_prepared, redact, redact_data, resolve, secret_names, truthy, validate, view_of_instance, cron_check, Slot};
use crate::automations::automations::catalog::has_command;

// The run executor (00-COMMON 4.4, 4.7): one thread per run, steps in
// order, a run record written at the start and after every step, and an
// automations/run event after every change.

pub const OUTPUT_LIMIT: usize = 64 * 1024;
pub const MAX_QUEUED: usize = 10;
pub const MAX_CHAIN: i64 = 3;

/// Fires automations/run with {run, automation, status, step}.
pub fn fire_run_event(run: &DataObject, step: Option<&str>) {
    let mut d = DataObject::new();
    d.put_string("run", &run.try_get_string("id").unwrap_or_default());
    d.put_string("automation", &run.try_get_string("automation").unwrap_or_default());
    d.put_string("status", &run.try_get_string("status").unwrap_or_default());
    match step {
        Some(s) => d.put_string("step", s),
        None => d.put_null("step"),
    }
    flowlang::appserver::fire_event("automations", "run", d);
}

fn save_and_fire(run: &DataObject, step: Option<&str>) {
    if let Err(e) = store_run(run) {
        eprintln!("automations: could not write run {}: {}", run.try_get_string("id").unwrap_or_default(), e);
    }
    fire_run_event(run, step);
}

/// The step entries of a new run record, all pending.
fn pending_steps(automation: &DataObject) -> DataArray {
    let mut out = DataArray::new();
    let steps = automation.try_get_array("steps").unwrap_or_else(|_| DataArray::new());
    for s in steps.objects() {
        let s = s.object();
        let mut r = DataObject::new();
        for k in ["id", "name", "kind"] {
            r.put_string(k, &s.try_get_string(k).unwrap_or_default());
        }
        match s.try_get_string("peer") {
            Ok(p) if !p.is_empty() => r.put_string("peer", &p),
            _ => r.put_null("peer"),
        }
        r.put_string("status", "pending");
        r.put_null("started");
        r.put_int("ms", 0);
        r.put_int("attempt", 0);
        r.put_null("input");
        r.put_null("output");
        r.put_null("error");
        out.push_object(r);
    }
    out
}

/// Marks the steps from index `from` skipped with a reason.
fn skip_rest(run: &DataObject, from: usize, why: &str) {
    let steps = run.get_array("steps");
    for i in from..steps.len() {
        let mut s = steps.get_object(i);
        if s.try_get_string("status").unwrap_or_default() == "pending" {
            s.put_string("status", "skipped");
            s.put_string("error", why);
        }
    }
}

fn finish(run: &mut DataObject, status: &str, error: Option<&str>) {
    run.put_string("status", status);
    run.put_int("finished", now_ms());
    if let Some(e) = error {
        if !run.has("error") || run.get_property("error").is_null() {
            run.put_string("error", e);
        }
    }
    if status == "failed" {
        alert_failed(run);
    }
}

/// A failed run goes to Newbound's Alerts ("automations.failed", declared in
/// _ASSETS/alerts.json): a pop-up on any open page, or a system notification.
/// Not for a run someone is watching (started from the editor: the run
/// opens in front of them). An older Newbound has no NOTIFY handler, and the
/// event goes nowhere.
fn alert_failed(run: &DataObject) {
    if is_watched(run) {
        return;
    }
    let name = run.try_get_string("name").ok().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "An automation".to_string());
    let error = run.try_get_string("error").unwrap_or_default();
    let mut a = DataObject::new();
    a.put_string("kind", "automations.failed");
    a.put_string("title", &format!("{} failed", name));
    a.put_string("body", if error.is_empty() { "Open the run to see which step failed." } else { &error });
    a.put_string("url", &format!("../automations/index.html#runs/{}", run.try_get_string("id").unwrap_or_default()));
    a.put_string("tag", &format!("automations-failed-{}", run.try_get_string("automation").unwrap_or_default()));
    a.put_string("level", "error");
    let mut d = DataObject::new();
    d.put_object("alert", a);
    flowlang::appserver::fire_event("app", "NOTIFY", d);
}

/// Starts a run of an automation. `trigger` is {kind, at?, data?, body?,
/// query?, headers?}; `by` is who or what started it. Returns the run
/// record as first written (running, queued, skipped or failed). The steps
/// run on their own thread.
pub fn start_run(automation_id: &str, trigger: DataObject, by: &str, retry_of: Option<&str>, chain: i64) -> Result<DataObject, String> {
    let automation = load_automation(automation_id)?;
    let rid = new_id();
    let mut run = DataObject::new();
    run.put_string("id", &rid);
    run.put_string("automation", automation_id);
    run.put_string("name", &automation.try_get_string("name").unwrap_or_default());
    let mut trig = trigger.deep_copy();
    if !trig.has("at") {
        trig.put_int("at", now_ms());
    }
    if !trig.has("data") {
        trig.put_object("data", DataObject::new());
    }
    run.put_object("trigger", trig);
    run.put_string("status", "running");
    run.put_int("started", now_ms());
    run.put_null("finished");
    run.put_string("by", by);
    run.put_string("owner", &automation.try_get_string("owner").unwrap_or_default());
    match retry_of {
        Some(r) => run.put_string("retry_of", r),
        None => run.put_null("retry_of"),
    }
    run.put_int("chain", chain);
    run.put_null("error");
    run.put_array("steps", pending_steps(&automation));

    // Validation happens again at run time: the instance may have changed.
    let problems = validate(&automation, &view_of_instance(), &cron_check);
    if !problems.is_empty() {
        skip_rest(&run, 0, "Not run: the automation isn't valid on this instance.");
        finish(&mut run, "failed", Some(&problems.join(" ")));
        save_and_fire(&run, None);
        return Ok(run);
    }

    let concurrency = automation.try_get_string("concurrency").unwrap_or_else(|_| "skip".to_string());
    {
        let _g = state_lock();
        let mut active = engine_state("active");
        if let Ok(other) = active.try_get_string(automation_id) {
            if concurrency == "queue" {
                let mut queue = engine_state("queue");
                let mut q = queue.try_get_array(automation_id).unwrap_or_else(|_| DataArray::new());
                if q.len() < MAX_QUEUED {
                    q.push_string(&rid);
                    queue.put_array(automation_id, q);
                    run.put_string("status", "queued");
                    save_and_fire(&run, None);
                    return Ok(run);
                }
                skip_rest(&run, 0, "Not run.");
                finish(&mut run, "skipped", Some(&format!("{} runs of this automation were already waiting.", MAX_QUEUED)));
            } else {
                skip_rest(&run, 0, "Not run.");
                finish(&mut run, "skipped", Some(&format!("Another run of this automation ({}) was still running.", other)));
            }
            save_and_fire(&run, None);
            return Ok(run);
        }
        active.put_string(automation_id, &rid);
    }
    save_and_fire(&run, None);
    let aid = automation_id.to_string();
    let rid2 = rid.clone();
    std::thread::spawn(move || execute_run(&aid, &rid2));
    Ok(run)
}

/// A step's outcome: ok, its output (owned), the error sentence.
pub struct Outcome {
    pub ok: bool,
    pub output: Slot,
    pub error: Option<String>,
}

fn failed(msg: &str) -> Outcome {
    Outcome { ok: false, output: Slot::V(Data::DNull), error: Some(msg.to_string()) }
}

/// Whether `owner` may run a command, by the same rule as the platform's
/// check_security, with the owner's current groups.
pub fn may_run(owner: &str, command: &flowlang::command::Command) -> bool {
    let g = DataStore::globals();
    if !g.has("system") {
        return false;
    }
    let system = g.get_object("system");
    let config = system.get_object("config");
    let security_on = match config.get_property("security") {
        Data::DBoolean(b) => b,
        Data::DString(s) => s == "on" || s == "true",
        _ => true,
    };
    if !security_on {
        return true;
    }
    let libraries = system.get_object("libraries");
    if !libraries.has(&command.lib) {
        return false;
    }
    let lib = libraries.get_object(&command.lib);
    let lib_readers: Vec<String> = lib.try_get_array("readers")
        .map(|a| a.objects().iter().filter(|d| d.is_string()).map(|d| d.string()).collect())
        .unwrap_or_default();
    let anon_lib = lib_readers.iter().any(|r| r == "anonymous");
    if anon_lib && command.readers.iter().any(|r| r == "anonymous") {
        return true;
    }
    if !system.has("users") || !system.get_object("users").has(owner) {
        return false;
    }
    let user = system.get_object("users").get_object(owner);
    let groups: Vec<String> = user.try_get_array("groups")
        .map(|a| a.objects().iter().filter(|d| d.is_string()).map(|d| d.string()).collect())
        .unwrap_or_default();
    if groups.iter().any(|g| g == "admin") {
        return true;
    }
    groups.iter().any(|g| (anon_lib || lib_readers.contains(g)) && command.readers.contains(g))
}

/// A short-lived session for the owner, for commands that declare
/// nn_sessionid (they learn who is calling from it). Removed after the step.
fn owner_session(owner: &str) -> Option<String> {
    let g = DataStore::globals();
    let system = g.get_object("system");
    if !system.has("users") || !system.get_object("users").has(owner) {
        return None;
    }
    let sid = format!("automations-{}", crate::automations::automations::save::new_token().ok()?);
    let mut s = DataObject::new();
    s.put_int("count", 0);
    s.put_string("id", &sid);
    s.put_string("username", owner);
    s.put_object("user", system.get_object("users").get_object(owner));
    s.put_int("expire", now_ms() + 3_600_000);
    let mut sessions = system.get_object("sessions");
    sessions.put_object(&sid, s);
    Some(sid)
}

fn drop_session(sid: &Option<String>) {
    if let Some(sid) = sid {
        let mut sessions = DataStore::globals().get_object("system").get_object("sessions");
        sessions.remove_property(sid);
    }
}

/// Runs lib.ctl.cmd with `args` as the owner, on another thread, waiting
/// at most `timeout`. Ok(reply) for any reply (including status err).
pub fn call_as_owner(owner: &str, lib: &str, ctl: &str, cmd: &str, args: DataObject, timeout: Duration) -> Result<DataObject, String> {
    if !has_command(lib, ctl, cmd) {
        return Err(format!("There is no command {}.{}.{} on this instance.", lib, ctl, cmd));
    }
    let command = flowlang::command::Command::lookup(lib, ctl, cmd);
    if !may_run(owner, &command) {
        return Err(format!("{} may not run {}.{}.{} (the automation runs with its owner's permissions).", owner, lib, ctl, cmd));
    }
    let mut args = args;
    let mut session = None;
    if command.params.iter().any(|p| p.0 == "nn_sessionid") && !args.has("nn_sessionid") {
        session = owner_session(owner);
        args.put_string("nn_sessionid", session.as_deref().unwrap_or(""));
    }
    // The reply is handed back inside a holder object, so it stays alive
    // across the channel.
    let (tx, rx) = std::sync::mpsc::channel::<Result<DataObject, String>>();
    std::thread::spawn(move || {
        let r = call_prepared(&command, args);
        let _ = tx.send(r);
    });
    let res = rx.recv_timeout(timeout);
    drop_session(&session);
    match res {
        Ok(r) => r,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(format!("Timed out after {} s.", timeout.as_secs().max(1))),
        Err(_) => Err("The command stopped without an answer.".to_string()),
    }
}

/// The reply without the platform's envelope fields.
fn reply_body(reply: &DataObject) -> DataObject {
    let mut o = reply.deep_copy();
    for k in ["status", "nn_return_type", "pid"] {
        o.remove_property(k);
    }
    o
}

/// Runs one step with its resolved params.
fn dispatch(kind: &str, peer: &str, params: &DataObject, owner: &str, timeout: Duration, aid: &str, rid: &str, sid: &str, secrets: &[(String, String)]) -> Outcome {
    let (lib, ctl, cmd, args) = match kind {
        "command" => {
            let args = match params.try_get_object("params") {
                Ok(p) => p.deep_copy(),
                Err(_) => DataObject::new(),
            };
            (params.try_get_string("lib").unwrap_or_default(), params.try_get_string("ctl").unwrap_or_default(),
             params.try_get_string("cmd").unwrap_or_default(), args)
        }
        "script" | "http" | "mcp" => {
            let (ctl, cmd) = match kind { "script" => ("scripts", "run"), "http" => ("http", "request"), _ => ("mcp", "call") };
            let mut args = params.deep_copy();
            if kind == "script" {
                args.put_string("automation_id", aid);
                args.put_string("run_id", rid);
                args.put_string("step_id", sid);
            }
            // Required text params of the runners: "" is the default shell.
            if kind == "script" && !args.has("shell") { args.put_string("shell", ""); }
            if kind == "http" && !args.has("method") { args.put_string("method", "GET"); }
            if kind == "script" || kind == "http" {
                // The resolved secrets with their names, so the runner
                // masks them as ••••(name) in everything it returns, logs
                // and fires.
                let mut red = DataArray::new();
                for (n, v) in secrets {
                    let mut s = DataObject::new();
                    s.put_string("name", n);
                    s.put_string("value", v);
                    red.push_object(s);
                }
                args.put_array("redact", red);
            }
            if kind == "mcp" {
                // mcp.call refuses a tool whose fingerprint changed since the
                // step was saved; null when the step has none.
                for k in ["args", "fingerprint"] {
                    if !args.has(k) { args.put_null(k); }
                }
            }
            if !args.has("timeout_secs") || args.get_property("timeout_secs").is_null() {
                let max = if kind == "mcp" { 600 } else { 86_400 };
                args.put_int("timeout_secs", (timeout.as_secs() as i64).clamp(1, max));
            }
            ("automations".to_string(), ctl.to_string(), cmd.to_string(), args)
        }
        _ => return failed(&format!("{} steps can't run here.", kind)),
    };
    if !peer.is_empty() {
        return crate::automations::engine::run::run_on_peer(peer, owner, &lib, &ctl, &cmd, args, timeout);
    }
    // Give the step's own timeout a moment more, so a step that times out
    // by itself (a script, a request) answers before the engine gives up.
    let wait = if kind == "command" { timeout } else { timeout + Duration::from_secs(10) };
    let res = match kind {
        // Script and HTTP steps call the runners directly (their commands'
        // functions), after the same owner check a command step gets.
        "script" => call_fn_as_owner(owner, &lib, &ctl, &cmd, args, wait,
            |a| crate::automations::scripts::run::run_script(&a)),
        "http" => call_fn_as_owner(owner, &lib, &ctl, &cmd, args, wait,
            |a| crate::automations::http::request::http_request(&a)),
        _ => call_as_owner(owner, &lib, &ctl, &cmd, args, wait),
    };
    match res {
        Err(e) => {
            if e.starts_with("Timed out") && kind == "script" {
                crate::automations::scripts::run::cancel_step(rid, sid);
            }
            failed(&e)
        }
        Ok(reply) => outcome_of(&reply),
    }
}

/// Runs a Rust function as if it were lib.ctl.cmd: the owner must be
/// allowed to run that command; the function runs on its own thread and is
/// waited for at most `timeout`.
pub fn call_fn_as_owner(owner: &str, lib: &str, ctl: &str, cmd: &str, args: DataObject, timeout: Duration,
                        f: fn(DataObject) -> DataObject) -> Result<DataObject, String> {
    if !has_command(lib, ctl, cmd) {
        return Err(format!("There is no command {}.{}.{} on this instance.", lib, ctl, cmd));
    }
    let command = flowlang::command::Command::lookup(lib, ctl, cmd);
    if !may_run(owner, &command) {
        return Err(format!("{} may not run {}.{}.{} (the automation runs with its owner's permissions).", owner, lib, ctl, cmd));
    }
    let (tx, rx) = std::sync::mpsc::channel::<Result<DataObject, String>>();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(args)));
        let _ = tx.send(r.map_err(|_| "The step stopped unexpectedly.".to_string()));
    });
    match rx.recv_timeout(timeout) {
        Ok(r) => r,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(format!("Timed out after {} s.", timeout.as_secs().max(1))),
        Err(_) => Err("The step stopped without an answer.".to_string()),
    }
}

/// Reads a command's reply (FLAT or not) as a step outcome: status err is
/// a failure; so is `ok: false` (scripts, HTTP, MCP).
pub fn outcome_of(reply: &DataObject) -> Outcome {
    let body = reply_body(reply);
    if reply.try_get_string("status").unwrap_or_default() == "err" {
        let msg = reply.try_get_string("msg").unwrap_or_else(|_| "The command failed.".to_string());
        return Outcome { ok: false, output: Slot::O(body), error: Some(msg) };
    }
    // A non-FLAT reply can carry a FLAT error inside data (peerReplyError).
    if let Ok(d) = reply.try_get_object("data") {
        if d.try_get_string("status").unwrap_or_default() == "err" {
            let msg = d.try_get_string("msg").unwrap_or_else(|_| "The command failed.".to_string());
            return Outcome { ok: false, output: Slot::O(body), error: Some(msg) };
        }
    }
    if let Ok(false) = reply.try_get_boolean("ok") {
        let msg = reply.try_get_string("error").ok().filter(|e| !e.is_empty())
            .or_else(|| reply.try_get_boolean("cancelled").ok().filter(|c| *c).map(|_| "The script was cancelled.".to_string()))
            .or_else(|| reply.try_get_int("exit_code").ok().map(|c| format!("The script exited with code {}.", c)))
            .or_else(|| reply.try_get_boolean("timed_out").ok().filter(|t| *t).map(|_| "The script timed out.".to_string()))
            .unwrap_or_else(|| "The step reported a failure.".to_string());
        return Outcome { ok: false, output: Slot::O(body), error: Some(msg) };
    }
    Outcome { ok: true, output: Slot::O(body), error: None }
}

/// The output as stored: at most 64 KB of JSON; more is cut with a note.
pub fn stored_output(d: &Data) -> Slot {
    let text = match d {
        Data::DObject(_) => d.object().to_string(),
        Data::DArray(_) => d.array().to_string(),
        Data::DString(s) => s.clone(),
        _ => return Slot::V(d.clone()),
    };
    if text.len() <= OUTPUT_LIMIT {
        return Slot::copy_of(d);
    }
    let mut cut = OUTPUT_LIMIT;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    let mut o = DataObject::new();
    o.put_boolean("truncated", true);
    o.put_int("bytes", text.len() as i64);
    o.put_string("text", &text[..cut]);
    o.put_string("note", &format!("… {} bytes more", text.len() - cut));
    Slot::O(o)
}

fn cancelled(rid: &str) -> bool {
    engine_state("cancel").has(rid)
}

/// Sleeps in short slices, returning early (true) when the run is cancelled.
fn sleep_unless_cancelled(rid: &str, d: Duration) -> bool {
    let end = std::time::Instant::now() + d;
    while std::time::Instant::now() < end {
        if cancelled(rid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    cancelled(rid)
}

/// The run thread.
pub fn execute_run(automation_id: &str, rid: &str) {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_steps(automation_id, rid)));
    if let Err(p) = res {
        let msg = if let Some(s) = p.downcast_ref::<String>() { s.clone() } else if let Some(s) = p.downcast_ref::<&str>() { s.to_string() } else { "unknown".to_string() };
        eprintln!("automations: run {} stopped unexpectedly: {}", rid, msg);
        if let Ok((_, mut run)) = find_run(rid) {
            if run.try_get_string("status").unwrap_or_default() == "running" {
                skip_rest(&run, 0, "Not run.");
                finish(&mut run, "failed", Some(&format!("The run stopped unexpectedly: {}", msg)));
                save_and_fire(&run, None);
            }
        }
    }
    after_run(automation_id, rid);
}

fn run_steps(automation_id: &str, rid: &str) {
    let (_, mut run) = match find_run(rid) {
        Ok(x) => x,
        Err(e) => { eprintln!("automations: {}", e); return; }
    };
    let automation = match load_automation(automation_id) {
        Ok(a) => a,
        Err(e) => {
            skip_rest(&run, 0, "Not run.");
            finish(&mut run, "failed", Some(&e));
            save_and_fire(&run, None);
            return;
        }
    };
    if run.try_get_string("status").unwrap_or_default() == "queued" {
        run.put_string("status", "running");
        run.put_int("started", now_ms());
        save_and_fire(&run, None);
    }
    let owner = automation.try_get_string("owner").unwrap_or_default();
    let started = run.get_int("started");
    let run_timeout = automation.try_get_int("timeout_secs").unwrap_or(3600);
    let deadline = started + run_timeout * 1000;

    let mut ctx = DataObject::new();
    ctx.put_object("trigger", run.get_object("trigger").deep_copy());
    ctx.put_object("steps", DataObject::new());
    let mut r = DataObject::new();
    r.put_string("id", rid);
    ctx.put_object("run", r);
    let mut a = DataObject::new();
    a.put_string("id", automation_id);
    a.put_string("name", &automation.try_get_string("name").unwrap_or_default());
    ctx.put_object("automation", a);

    let steps = automation.get_array("steps");
    let records = run.get_array("steps");
    // A try ("Try this step") runs the steps up to and including `until`.
    let until = run.get_object("trigger").try_get_string("until").unwrap_or_default();
    let mut run_failed = false;
    let mut stopped = false;
    for i in 0..steps.len() {
        let step = steps.get_object(i);
        let sid = step.get_string("id");
        let kind = step.get_string("kind");
        let mut rec = records.get_object(i);
        if cancelled(rid) {
            skip_rest(&run, i, "Cancelled before this step.");
            finish(&mut run, "cancelled", Some("Cancelled."));
            save_and_fire(&run, None);
            return;
        }
        if now_ms() >= deadline {
            skip_rest(&run, i, "Not run: the run ran out of time.");
            finish(&mut run, "failed", Some(&format!("The run took longer than {} s.", run_timeout)));
            save_and_fire(&run, None);
            return;
        }
        rec.put_string("status", "running");
        let t0 = now_ms();
        rec.put_int("started", t0);
        {
            let mut cur = engine_state("current");
            let mut c = DataObject::new();
            c.put_string("step", &sid);
            c.put_string("kind", &kind);
            cur.put_object(rid, c);
        }
        save_and_fire(&run, Some(&sid));

        // Secrets are resolved here, just before the step, and only here.
        let params_t = step.get_property("params");
        let when_t = step.get_property("when");
        let mut names = secret_names(&params_t);
        for n in secret_names(&when_t) {
            if !names.contains(&n) { names.push(n); }
        }
        let mut secrets: Vec<(String, String)> = Vec::new();
        let mut outcome: Option<Outcome> = None;
        match resolve_secrets(&names) {
            Ok(map) => {
                for n in &names {
                    if let Some(v) = map.get(n) { secrets.push((n.clone(), v.clone())); }
                }
            }
            Err(e) => outcome = Some(failed(&e)),
        }
        let lookup_secret = |n: &str| -> Result<String, String> {
            secrets.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone())
                .ok_or_else(|| format!("There is no secret named {} in the vault.", n))
        };

        let mut skipped_by_when = false;
        if outcome.is_none() && !when_t.is_null() {
            match resolve(&when_t, &ctx, &lookup_secret) {
                Err(e) => outcome = Some(failed(&e)),
                Ok(v) => {
                    let yes = truthy(&v.data());
                    if kind == "condition" {
                        let mut o = DataObject::new();
                        o.set_property("value", v.data());
                        outcome = Some(Outcome { ok: true, output: Slot::O(o), error: None });
                        if !yes { stopped = true; }
                    } else if !yes {
                        skipped_by_when = true;
                    }
                }
            }
        }

        let mut attempt = 0;
        if outcome.is_none() && !skipped_by_when {
            match resolve(&params_t, &ctx, &lookup_secret) {
                Err(e) => outcome = Some(failed(&e)),
                Ok(p) => {
                    let pd = p.data();
                    let red = redact_data(&pd, &secrets);
                    rec.set_property("input", red.data());
                    let params = if pd.is_object() { pd.object() } else { DataObject::new() };
                    let retries = step.try_get_int("retries").unwrap_or(0).clamp(0, 5);
                    let peer = step.try_get_string("peer").unwrap_or_default();
                    loop {
                        attempt += 1;
                        rec.put_int("attempt", attempt);
                        let left = (deadline - now_ms()).max(1000) / 1000;
                        let secs = step.try_get_int("timeout_secs").unwrap_or(300).clamp(1, 86400).min(left);
                        let o = dispatch(&kind, &peer, &params, &owner, Duration::from_secs(secs as u64), automation_id, rid, &sid, &secrets);
                        if o.ok || attempt > retries {
                            outcome = Some(o);
                            break;
                        }
                        // Backoff 2, 4, 8, 16, 32 s, cut short by a cancel.
                        let wait = Duration::from_secs(1u64 << attempt.min(5));
                        if sleep_unless_cancelled(rid, wait) {
                            outcome = Some(o);
                            break;
                        }
                    }
                }
            }
        }

        let ms = now_ms() - t0;
        rec.put_int("ms", ms);
        let mut cstep = DataObject::new();
        cstep.put_int("ms", ms);
        cstep.put_int("attempt", attempt);
        if skipped_by_when {
            rec.put_string("status", "skipped");
            rec.put_string("error", "Skipped: its condition (when) was false.");
            cstep.put_boolean("ok", false);
            cstep.put_boolean("skipped", true);
            cstep.put_string("error", "skipped");
            cstep.put_null("output");
        } else {
            let o = outcome.unwrap_or_else(|| failed("The step did not run."));
            rec.put_string("status", if o.ok { "ok" } else { "failed" });
            let shown = redact_data(&o.output.data(), &secrets);
            let stored = stored_output(&shown.data());
            rec.set_property("output", stored.data());
            match &o.error {
                Some(e) => {
                    rec.put_string("error", &redact(e, &secrets));
                    cstep.put_string("error", e);
                }
                None => {
                    rec.put_null("error");
                    cstep.put_null("error");
                }
            }
            cstep.put_boolean("ok", o.ok);
            cstep.set_property("output", o.output.data());
            if !o.ok && cancelled(rid) {
                // Stopped by engine.cancel while it ran.
                rec.put_string("error", "Cancelled while it ran.");
                ctx.get_object("steps").put_object(&sid, cstep);
                skip_rest(&run, i + 1, "Cancelled before this step.");
                finish(&mut run, "cancelled", Some("Cancelled."));
                engine_state("current").remove_property(rid);
                save_and_fire(&run, Some(&sid));
                return;
            }
            if !o.ok {
                if run.get_property("error").is_null() {
                    let e = o.error.clone().unwrap_or_default();
                    run.put_string("error", &redact(&format!("Step {} ({}): {}", i + 1, sid, e), &secrets));
                }
                run_failed = true;
                if !step.try_get_boolean("continue_on_error").unwrap_or(false) {
                    ctx.get_object("steps").put_object(&sid, cstep);
                    skip_rest(&run, i + 1, &format!("Not run: step {} ({}) failed.", i + 1, sid));
                    finish(&mut run, "failed", None);
                    engine_state("current").remove_property(rid);
                    save_and_fire(&run, Some(&sid));
                    return;
                }
            }
        }
        ctx.get_object("steps").put_object(&sid, cstep);
        engine_state("current").remove_property(rid);
        if !stopped && !until.is_empty() && sid == until {
            let name = step.try_get_string("name").ok().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| sid.clone());
            skip_rest(&run, i + 1, &format!("Not run: this run stopped after step {}.", name));
            run.put_string("note", &format!("Stopped after step {} (Run up to here).", name));
            finish(&mut run, if run_failed { "failed" } else { "ok" }, None);
            save_and_fire(&run, Some(&sid));
            return;
        }
        if stopped {
            skip_rest(&run, i + 1, &format!("Not run: stopped by condition (step {}).", sid));
            run.put_string("note", "Stopped by condition.");
            finish(&mut run, if run_failed { "failed" } else { "ok" }, None);
            save_and_fire(&run, Some(&sid));
            return;
        }
        save_and_fire(&run, Some(&sid));
    }
    if cancelled(rid) && run.get_array("steps").objects().iter().any(|s| s.object().try_get_string("status").unwrap_or_default() == "pending") {
        skip_rest(&run, 0, "Cancelled before this step.");
        finish(&mut run, "cancelled", Some("Cancelled."));
    } else {
        finish(&mut run, if run_failed { "failed" } else { "ok" }, None);
    }
    save_and_fire(&run, None);
}

/// After a run ends: free its slot, start the next queued run, prune the
/// history, and start on_failure.
fn after_run(automation_id: &str, rid: &str) {
    let next = {
        let _g = state_lock();
        let mut active = engine_state("active");
        if active.try_get_string(automation_id).map(|r| r == rid).unwrap_or(false) {
            active.remove_property(automation_id);
        }
        engine_state("cancel").remove_property(rid);
        engine_state("current").remove_property(rid);
        let mut queue = engine_state("queue");
        let mut next = None;
        if let Ok(q) = queue.try_get_array(automation_id) {
            if q.len() > 0 {
                let n = q.get_string(0);
                let mut rest = DataArray::new();
                for i in 1..q.len() { rest.push_string(&q.get_string(i)); }
                queue.put_array(automation_id, rest);
                active.put_string(automation_id, &n);
                next = Some(n);
            }
        }
        next
    };
    if let Some(n) = next {
        let aid = automation_id.to_string();
        std::thread::spawn(move || execute_run(&aid, &n));
    }
    let _ = prune_runs(automation_id);
    if let Ok((_, mut run)) = find_run(rid) {
        // Not after "Run up to here" or a run someone is watching.
        if run.try_get_string("status").unwrap_or_default() == "failed" && run_until(&run).is_none() && !is_watched(&run) {
            start_on_failure(&mut run);
        }
    }
}

/// Starts the automation's on_failure automation with {run, automation,
/// error}, at most MAX_CHAIN hops along a chain, and notes it on the run.
fn start_on_failure(run: &mut DataObject) {
    let aid = run.try_get_string("automation").unwrap_or_default();
    let target = match load_automation(&aid) {
        Ok(a) => a.try_get_string("on_failure").unwrap_or_default(),
        Err(_) => return,
    };
    if target.is_empty() {
        return;
    }
    let chain = run.try_get_int("chain").unwrap_or(0);
    let mut note = DataObject::new();
    note.put_string("automation", &target);
    if chain >= MAX_CHAIN {
        note.put_string("error", &format!("Not started: on-failure automations already chained {} times.", MAX_CHAIN));
    } else {
        let mut t = DataObject::new();
        t.put_string("kind", "on_failure");
        let mut d = DataObject::new();
        d.put_string("run", &run.try_get_string("id").unwrap_or_default());
        d.put_string("automation", &aid);
        d.put_string("error", &run.try_get_string("error").unwrap_or_default());
        t.put_object("data", d);
        match start_run(&target, t, &format!("on_failure of {}", aid), None, chain + 1) {
            Ok(r) => note.put_string("run", &r.try_get_string("id").unwrap_or_default()),
            Err(e) => note.put_string("error", &e),
        }
    }
    run.put_object("on_failure", note);
    let _ = store_run(run);
}

/// Keeps the newest keep_runs finished runs of an automation; never
/// touches a running or queued one. Returns how many were removed.
pub fn prune_runs(automation_id: &str) -> Result<i64, String> {
    let keep = settings().try_get_int("keep_runs").unwrap_or(DEFAULT_KEEP_RUNS).max(1) as usize;
    let runs = runs_of(automation_id);
    let mut removed = 0;
    for r in runs.iter().skip(keep) {
        let st = r.try_get_string("status").unwrap_or_default();
        if st == "running" || st == "queued" {
            continue;
        }
        let rid = r.try_get_string("id").unwrap_or_default();
        if let Ok(p) = run_path(automation_id, &rid) {
            if std::fs::remove_file(&p).is_ok() {
                removed += 1;
            }
        }
        if let Ok(d) = run_log_dir(automation_id, &rid) {
            if d.is_dir() {
                let _ = std::fs::remove_dir_all(&d);
            }
        }
    }
    Ok(removed)
}

/// Asks a run to stop after its current step; a running script step is
/// killed (automations.scripts.cancel, when installed); a queued run never
/// starts. Returns a sentence saying what happened.
pub fn cancel_run(rid: &str) -> Result<String, String> {
    let (aid, mut run) = find_run(rid)?;
    let status = run.try_get_string("status").unwrap_or_default();
    match status.as_str() {
        "queued" => {
            {
                let _g = state_lock();
                let mut queue = engine_state("queue");
                if let Ok(q) = queue.try_get_array(&aid) {
                    let mut rest = DataArray::new();
                    for i in 0..q.len() {
                        if q.get_string(i) != rid { rest.push_string(&q.get_string(i)); }
                    }
                    queue.put_array(&aid, rest);
                }
            }
            skip_rest(&run, 0, "Cancelled before this step.");
            finish(&mut run, "cancelled", Some("Cancelled while waiting."));
            save_and_fire(&run, None);
            Ok("The run was waiting; it won't start.".to_string())
        }
        "running" => {
            engine_state("cancel").put_boolean(rid, true);
            // Kills the whole process tree of a script step running now.
            if crate::automations::scripts::run::cancel_run(rid) > 0 {
                return Ok("The running script was stopped; the run ends now.".to_string());
            }
            Ok("The run stops after the current step.".to_string())
        }
        other => Err(format!("That run has already ended ({}).", other)),
    }
}

/// A peer's display name and whether it has a live connection.
pub fn peer_status(peer: &str) -> Option<(String, bool)> {
    let g = DataStore::globals();
    let system = g.get_object("system");
    if !system.has("users") || !system.get_object("users").has(peer) {
        return None;
    }
    let u = system.get_object("users").get_object(peer);
    let name = u.try_get_string("displayname").ok().filter(|n| !n.is_empty()).unwrap_or_else(|| peer.to_string());
    let connected = u.try_get_array("connections").map(|c| c.len() > 0).unwrap_or(false);
    Some((name, connected))
}

/// Peels the envelopes a remote call comes back in (peer.service.exec,
/// then the peer's app.exec, then the command's own reply), stopping at
/// the first error.
pub fn unwrap_remote(reply: &DataObject) -> DataObject {
    let mut cur = reply.clone();
    for _ in 0..4 {
        if cur.try_get_string("status").unwrap_or_default() == "err" {
            return cur;
        }
        let envelope_only = cur.clone().keys().iter().all(|k| ["status", "data", "nn_return_type", "pid"].contains(&k.as_str()));
        match cur.try_get_object("data") {
            Ok(d) if envelope_only && d.has("status") => cur = d,
            _ => return cur,
        }
    }
    cur
}

/// Runs a step's command on another peer (F9), through the peer
/// connection (peer.service.exec -> the peer's app.exec). On the peer it
/// runs with the permissions that peer gives this device.
pub fn run_on_peer(peer: &str, owner: &str, lib: &str, ctl: &str, cmd: &str, args: DataObject, timeout: Duration) -> Outcome {
    let Some((name, connected)) = peer_status(peer) else {
        return failed(&format!("{} is not a peer of this device.", peer));
    };
    if !connected {
        return failed(&format!("{} is offline: this device has no connection to it right now.", name));
    }
    let call = |app: &str, c: &str, params: DataObject, t: Duration| -> Result<DataObject, String> {
        let mut p = DataObject::new();
        p.put_string("uuid", peer);
        p.put_string("app", app);
        p.put_string("cmd", c);
        p.put_object("params", params);
        call_as_owner(owner, "peer", "service", "exec", p, t)
    };
    // Does the peer have the library?
    match call("app", "libs", DataObject::new(), Duration::from_secs(20)) {
        Err(e) => return failed(&format!("{} didn't answer: {}", name, e)),
        Ok(r) => {
            let r = unwrap_remote(&r);
            if r.try_get_string("status").unwrap_or_default() == "err" {
                return failed(&format!("{} refused: {}", name, r.try_get_string("msg").unwrap_or_default()));
            }
            let libs = r.try_get_array("data").unwrap_or_else(|_| DataArray::new());
            let has = libs.objects().iter().any(|l| l.is_object() && l.object().try_get_string("id").map(|i| i == lib).unwrap_or(false));
            if !has {
                return failed(&format!("{} doesn't have {}. Install it there first.", name, lib));
            }
        }
    }
    // The command's record id, from this device's copy of the library
    // (the store is the same on both sides).
    let store = DataStore::new();
    let id = crate::automations::automations::catalog::controls_of(&store, lib).into_iter()
        .filter(|(n, _)| n == ctl)
        .flat_map(|(_, cid)| crate::automations::automations::catalog::commands_of(&store, lib, &cid))
        .find(|(n, _)| n == cmd).map(|(_, id)| id);
    let Some(id) = id else {
        return failed(&format!("This device doesn't have {}.{}.{}, so it can't name it on {}.", lib, ctl, cmd, name));
    };
    let mut p = DataObject::new();
    p.put_string("lib", lib);
    p.put_string("id", &id);
    p.put_object("args", args);
    match call("app", "exec", p, timeout) {
        Err(e) => failed(&format!("{}: {}", name, e)),
        Ok(r) => {
            let inner = unwrap_remote(&r);
            let mut o = outcome_of(&inner);
            if let Some(e) = &o.error {
                if e.contains("No such command") || e.contains("not found") || e.contains("Not an object") || e.contains("No such") {
                    o.error = Some(format!("{} doesn't have {}.{}.{}. Install the current {} there first.", name, lib, ctl, cmd, lib));
                } else {
                    o.error = Some(format!("On {}: {}", name, e));
                }
            }
            o
        }
    }
}

// ---- how a run started, and who started it (AUT-1 D4, D7) ----
//
// A run started with the Run button (automations.run) has trigger.by_button,
// trigger.example when it started with an example message, and
// trigger.watching when it was started from the editor. Records from before
// AUT-1 said test: true instead, or kind "manual"; they read as button runs.

fn trigger_bool(run: &DataObject, k: &str) -> bool {
    run.try_get_object("trigger").ok().and_then(|t| t.try_get_boolean(k).ok()).unwrap_or(false)
}

/// Started with the Run button (or Run now / Test run / Try this step before AUT-1).
pub fn by_button(run: &DataObject) -> bool {
    let kind = run.try_get_object("trigger").ok().and_then(|t| t.try_get_string("kind").ok()).unwrap_or_default();
    trigger_bool(run, "by_button") || trigger_bool(run, "test") || kind == "manual"
}

/// Someone is watching this run: started from the editor (or a test run,
/// before AUT-1). No failure alert, no on-failure automation.
pub fn is_watched(run: &DataObject) -> bool {
    trigger_bool(run, "watching") || trigger_bool(run, "test")
}

/// The step id a "Run up to here" run stops after, if any.
pub fn run_until(run: &DataObject) -> Option<String> {
    run.try_get_object("trigger").ok().and_then(|t| t.try_get_string("until").ok()).filter(|u| !u.is_empty())
}

/// How the run started, in the words the page shows: "run", "run · example",
/// "run up to 2" (2 = the step's place in the run), or the trigger's kind
/// ("schedule", "webhook", "event", "on_failure") for runs nobody pressed.
pub fn run_label(run: &DataObject) -> String {
    let kind = run.try_get_object("trigger").ok().and_then(|t| t.try_get_string("kind").ok()).unwrap_or_default();
    if !by_button(run) {
        return kind;
    }
    let mut s = match run_until(run) {
        Some(u) => {
            let n = run.try_get_array("steps").ok().and_then(|a| {
                a.objects().iter().position(|x| x.is_object() && x.object().try_get_string("id").unwrap_or_default() == u)
            });
            match n { Some(i) => format!("run up to {}", i + 1), None => "run up to a step".to_string() }
        }
        None => "run".to_string(),
    };
    if trigger_bool(run, "example") {
        s += " · example";
    }
    s
}

/// Who started a run, for the page (D7). `by` stays what was saved: a login
/// id, a peer's id, a trigger word ("schedule", "webhook", "event",
/// "on_failure of …") or "" when nobody could be told. Answers the name to
/// show (the person's or the device's name from Security, "" when it isn't
/// a person or device here), whether it is the viewer, and the kind:
/// "person", "peer" or "" (not a person, or unknown).
pub fn who_ran(by: &str, viewer: &str) -> (String, bool, String) {
    let me = !by.is_empty() && by == viewer;
    if by.is_empty() {
        return (String::new(), false, String::new());
    }
    let g = DataStore::globals();
    if !g.has("system") {
        return (String::new(), me, String::new());
    }
    let system = g.get_object("system");
    if !system.has("users") || !system.get_object("users").has(by) {
        return (String::new(), me, String::new());
    }
    let u = system.get_object("users").get_object(by);
    let name = u.try_get_string("displayname").ok().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| by.to_string());
    // Peers sign in with their peer id, a 36-character UUID.
    let kind = if by.len() == 36 && by.matches('-').count() == 4 { "peer" } else { "person" };
    (name, me, kind.to_string())
}

/// Adds by_name, by_me and by_kind (see who_ran) to a run or a list row.
pub fn add_who(o: &mut DataObject, viewer: &str) {
    let (name, me, kind) = who_ran(&o.try_get_string("by").unwrap_or_default(), viewer);
    o.put_string("by_name", &name);
    o.put_boolean("by_me", me);
    o.put_string("by_kind", &kind);
}

/// The run record as a list row.
pub fn run_summary(r: &DataObject) -> DataObject {
    let mut o = DataObject::new();
    for k in ["id", "automation", "name", "status", "by"] {
        o.put_string(k, &r.try_get_string(k).unwrap_or_default());
    }
    for k in ["started", "finished"] {
        match r.try_get_int(k) { Ok(v) => o.put_int(k, v), Err(_) => o.put_null(k) }
    }
    let trig = r.try_get_object("trigger").ok();
    o.put_string("trigger_kind", &trig.as_ref().and_then(|t| t.try_get_string("kind").ok()).unwrap_or_default());
    o.put_boolean("by_button", by_button(r));
    o.put_boolean("example", trig.as_ref().and_then(|t| t.try_get_boolean("example").ok()).unwrap_or(false));
    match run_until(r) { Some(u) => o.put_string("until", &u), None => o.put_null("until") }
    o.put_string("label", &run_label(r));
    for k in ["error", "retry_of", "note"] {
        match r.try_get_string(k) { Ok(v) => o.put_string(k, &v), Err(_) => o.put_null(k) }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }

    #[test]
    fn big_output_is_cut_with_a_note() {
        init();
        let mut o = DataObject::new();
        o.put_string("text", &"x".repeat(100_000));
        let s = stored_output(&Data::DObject(o.data_ref));
        let d = s.data().object();
        assert!(d.get_boolean("truncated"));
        assert!(d.get_string("text").len() <= OUTPUT_LIMIT);
        assert!(d.get_string("note").starts_with("… ") && d.get_string("note").ends_with(" bytes more"));
        let mut small = DataObject::new();
        small.put_string("text", "fine");
        assert_eq!(stored_output(&Data::DObject(small.data_ref)).data().object().get_string("text"), "fine");
    }

    #[test]
    fn labels_say_how_a_run_started() {
        init();
        let r = |j: &str| DataObject::from_string(j);
        let steps = r#""steps":[{"id":"s1"},{"id":"s2"},{"id":"s3"}]"#;
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"manual","by_button":true}}"#)), "run");
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"webhook","by_button":true,"example":true}}"#)), "run · example");
        assert_eq!(run_label(&r(&format!(r#"{{"trigger":{{"kind":"manual","by_button":true,"until":"s2"}},{}}}"#, steps))), "run up to 2");
        assert_eq!(run_label(&r(&format!(r#"{{"trigger":{{"kind":"event","by_button":true,"example":true,"until":"s3"}},{}}}"#, steps))), "run up to 3 · example");
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"schedule"}}"#)), "schedule");
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"webhook"}}"#)), "webhook");
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"on_failure"}}"#)), "on_failure");
        // Records from before AUT-1: test runs, tries and Run now read as runs.
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"webhook","test":true}}"#)), "run");
        assert_eq!(run_label(&r(&format!(r#"{{"trigger":{{"kind":"manual","test":true,"until":"s1"}},{}}}"#, steps))), "run up to 1");
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"manual"}}"#)), "run");
        assert_eq!(run_label(&r(r#"{"trigger":{"kind":"manual","test":true,"until":"gone"},"steps":[]}"#)), "run up to a step");
        assert!(is_watched(&r(r#"{"trigger":{"kind":"manual","test":true}}"#)));
        assert!(is_watched(&r(r#"{"trigger":{"kind":"manual","watching":true}}"#)));
        assert!(!is_watched(&r(r#"{"trigger":{"kind":"manual","by_button":true}}"#)));
        assert!(!by_button(&r(r#"{"trigger":{"kind":"schedule"}}"#)));
    }

    #[test]
    fn nobody_and_trigger_words_have_no_name() {
        init();
        assert_eq!(who_ran("", "admin"), (String::new(), false, String::new()));
        // No Security users in a unit test: a trigger word or an unknown
        // login has no name; the viewer is still "me".
        assert_eq!(who_ran("schedule", "admin"), (String::new(), false, String::new()));
        assert_eq!(who_ran("admin", "admin").1, true);
    }

    #[test]
    fn replies_become_outcomes() {
        init();
        let ok = outcome_of(&DataObject::from_string(r#"{"status":"ok","value":1,"nn_return_type":"FLAT","pid":0}"#));
        assert!(ok.ok && ok.output.data().object().get_int("value") == 1 && !ok.output.data().object().has("status"));
        let e = outcome_of(&DataObject::from_string(r#"{"status":"err","msg":"No."}"#));
        assert!(!e.ok && e.error.as_deref() == Some("No."));
        let inner = outcome_of(&DataObject::from_string(r#"{"status":"ok","data":{"status":"err","msg":"Peer said no."}}"#));
        assert_eq!(inner.error.as_deref(), Some("Peer said no."));
        let script = outcome_of(&DataObject::from_string(r#"{"status":"ok","ok":false,"exit_code":3}"#));
        assert_eq!(script.error.as_deref(), Some("The script exited with code 3."));
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["automation", "trigger_kind", "trigger_data", "by", "nn_sessionid"], || {
        let arg_0: String = o.get_string("automation");
        let arg_1: Data = o.get_property("trigger_kind");
        let arg_2: Data = o.get_property("trigger_data");
        let arg_3: Data = o.get_property("by");
        let arg_4: String = o.get_string("nn_sessionid");
        run(arg_0, arg_1, arg_2, arg_3, arg_4)
    })
}

pub fn run(automation: String, trigger_kind: Data, trigger_data: Data, by: Data, nn_sessionid: String) -> DataObject {
// Starts a run (the entry timers, events, webhooks and run_now use).
let kind = match &trigger_kind {
    Data::DString(s) if !s.is_empty() => s.clone(),
    _ => "manual".to_string(),
};
let mut trigger = DataObject::new();
trigger.put_string("kind", &kind);
match &trigger_data {
    Data::DObject(r) => trigger.put_object("data", DataObject::get(*r).deep_copy()),
    Data::DString(s) if !s.is_empty() => match DataObject::try_from_string(s) {
        Ok(o) => trigger.put_object("data", o),
        Err(_) => return reply_err("trigger_data must be a JSON object."),
    },
    Data::DNull | Data::DString(_) => trigger.put_object("data", DataObject::new()),
    _ => return reply_err("trigger_data must be a JSON object."),
}
let who = match &by {
    Data::DString(s) if !s.is_empty() => s.clone(),
    _ => session_user(&nn_sessionid),
};
match start_run(&automation, trigger, &who, None, 0) {
    Ok(r) => reply_obj(r),
    Err(e) => reply_err(&e),
}

}
