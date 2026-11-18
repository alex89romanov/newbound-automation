use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;

// The automation record (00-COMMON section 4.3): its shape, defaults and
// webhook token. list, get, duplicate and the engine use these helpers.

pub const TRIGGER_KINDS: [&str; 4] = ["manual", "schedule", "event", "webhook"];
pub const STEP_KINDS: [&str; 5] = ["command", "script", "http", "mcp", "condition"];
pub const MAX_STEPS: usize = 100;

fn kind_list(kinds: &[&str]) -> String {
    let (last, rest) = kinds.split_last().unwrap();
    format!("{} or {}", rest.join(", "), last)
}

fn opt_string(o: &DataObject, key: &str, what: &str) -> Result<Option<String>, String> {
    if !o.has(key) {
        return Ok(None);
    }
    match o.get_property(key) {
        Data::DNull => Ok(None),
        Data::DString(s) => Ok(Some(s)),
        _ => Err(format!("{} must be text.", what)),
    }
}

fn opt_bool(o: &DataObject, key: &str, what: &str) -> Result<Option<bool>, String> {
    if !o.has(key) {
        return Ok(None);
    }
    match o.get_property(key) {
        Data::DNull => Ok(None),
        Data::DBoolean(b) => Ok(Some(b)),
        Data::DString(s) if s == "true" || s == "false" => Ok(Some(s == "true")),
        _ => Err(format!("{} must be true or false.", what)),
    }
}

fn opt_int(o: &DataObject, key: &str, what: &str, min: i64, max: i64) -> Result<Option<i64>, String> {
    if !o.has(key) {
        return Ok(None);
    }
    let n = match o.get_property(key) {
        Data::DNull => return Ok(None),
        Data::DInt(i) => i,
        Data::DFloat(f) if f.fract() == 0.0 => f as i64,
        Data::DString(s) => s.trim().parse::<i64>().map_err(|_| format!("{} must be a whole number.", what))?,
        _ => return Err(format!("{} must be a whole number.", what)),
    };
    if n < min || n > max {
        return Err(format!("{} must be between {} and {}.", what, min, max));
    }
    Ok(Some(n))
}

fn step_label(i: usize, step: &DataObject) -> String {
    let id = step.try_get_string("id").unwrap_or_default();
    let name = step.try_get_string("name").unwrap_or_default();
    let mut s = format!("Step {}", i + 1);
    if !id.is_empty() && valid_id(&id) {
        s += &format!(" ({})", id);
    }
    if !name.trim().is_empty() {
        s += &format!(" \"{}\"", name.trim());
    }
    s
}

fn normalize_step(i: usize, step: &DataObject, seen: &mut Vec<String>) -> Result<DataObject, String> {
    let label = step_label(i, step);
    let id = opt_string(step, "id", &format!("{}: the id", label))?.unwrap_or_default();
    if !valid_id(&id) {
        return Err(format!("{}: its id must be 1 to 64 letters, digits, _ or -.", label));
    }
    if seen.contains(&id) {
        return Err(format!("{}: another step already has the id {}.", label, id));
    }
    seen.push(id.clone());
    let kind = opt_string(step, "kind", &format!("{}: the kind", label))?.unwrap_or_default();
    if !STEP_KINDS.contains(&kind.as_str()) {
        let shown = if kind.is_empty() { "no kind".to_string() } else { format!("the unknown kind '{}'", kind) };
        return Err(format!("{} has {}. Use {}.", label, shown, kind_list(&STEP_KINDS)));
    }
    let mut out = DataObject::new();
    out.put_string("id", &id);
    out.put_string("name", opt_string(step, "name", &format!("{}: the name", label))?.unwrap_or_default().trim());
    out.put_string("kind", &kind);
    match opt_string(step, "peer", &format!("{}: the peer", label))? {
        Some(p) if !p.is_empty() => {
            if kind == "condition" {
                return Err(format!("{}: a condition step can't run on another peer.", label));
            }
            if !valid_id(&p) {
                return Err(format!("{}: '{}' is not a peer id.", label, p));
            }
            out.put_string("peer", &p);
        }
        _ => out.put_null("peer"),
    }
    match opt_string(step, "when", &format!("{}: the condition", label))? {
        Some(w) if !w.trim().is_empty() => out.put_string("when", &w),
        _ => {
            if kind == "condition" {
                return Err(format!("{}: a condition step needs a condition (when).", label));
            }
            out.put_null("when");
        }
    }
    out.put_boolean("continue_on_error",
        opt_bool(step, "continue_on_error", &format!("{}: continue on error", label))?.unwrap_or(false));
    out.put_int("retries", opt_int(step, "retries", &format!("{}: retries", label), 0, 5)?.unwrap_or(0));
    out.put_int("timeout_secs",
        opt_int(step, "timeout_secs", &format!("{}: the timeout", label), 1, 86400)?.unwrap_or(300));
    let params = if step.has("params") {
        match step.get_property("params") {
            Data::DNull => DataObject::new(),
            Data::DObject(_) => step.get_object("params").deep_copy(),
            _ => return Err(format!("{}: params must be an object.", label)),
        }
    } else {
        DataObject::new()
    };
    out.put_object("params", params);
    Ok(out)
}

/// A clean automation record built from what a client sent: only known
/// fields, defaults filled, every path-ish value checked. `previous` is the
/// stored record when replacing. Returns the record and whether a new
/// webhook token must be made. The token hash is never taken from input.
pub fn normalize(input: &DataObject, previous: Option<&DataObject>, owner: &str, now: i64,
                 regenerate_token: bool) -> Result<(DataObject, bool), String> {
    let mut rec = DataObject::new();
    let id = match previous {
        Some(p) => p.get_string("id"),
        None => new_id(),
    };
    rec.put_string("id", &id);

    let name = opt_string(input, "name", "The name")?.unwrap_or_default().trim().to_string();
    if name.is_empty() {
        return Err("Give the automation a name.".to_string());
    }
    if name.chars().count() > 200 {
        return Err("The name is too long (200 characters at most).".to_string());
    }
    rec.put_string("name", &name);
    let desc = opt_string(input, "description", "The description")?.unwrap_or_default();
    if desc.chars().count() > 4000 {
        return Err("The description is too long (4000 characters at most).".to_string());
    }
    rec.put_string("description", &desc);
    let prev_enabled = previous.and_then(|p| p.try_get_boolean("enabled").ok()).unwrap_or(true);
    rec.put_boolean("enabled", opt_bool(input, "enabled", "enabled")?.unwrap_or(prev_enabled));
    rec.put_string("owner", owner);
    rec.put_int("created", previous.and_then(|p| p.try_get_int("created").ok()).unwrap_or(now));
    rec.put_int("updated", now);

    // Trigger: the kind is checked here; its own fields in the engine's
    // validation (Phase 2) and when it is armed.
    let mut trigger = if input.has("trigger") {
        match input.get_property("trigger") {
            Data::DNull => DataObject::new(),
            Data::DObject(_) => input.get_object("trigger").deep_copy(),
            _ => return Err("The trigger must be an object.".to_string()),
        }
    } else {
        DataObject::new()
    };
    if !trigger.has("kind") {
        trigger.put_string("kind", "manual");
    }
    let tkind = opt_string(&trigger, "kind", "The trigger kind")?.unwrap_or_default();
    if !TRIGGER_KINDS.contains(&tkind.as_str()) {
        return Err(format!("The trigger kind '{}' is unknown. Use {}.", tkind, kind_list(&TRIGGER_KINDS)));
    }
    trigger.remove_property("token_hash");
    trigger.remove_property("has_token");
    let mut needs_token = false;
    if tkind == "webhook" {
        let prev_hash = previous
            .and_then(|p| p.try_get_object("trigger").ok())
            .filter(|t| t.try_get_string("kind").unwrap_or_default() == "webhook")
            .and_then(|t| t.try_get_string("token_hash").ok())
            .unwrap_or_default();
        if regenerate_token || prev_hash.is_empty() {
            needs_token = true;
        } else {
            trigger.put_string("token_hash", &prev_hash);
        }
    }
    rec.put_object("trigger", trigger);

    let concurrency = opt_string(input, "concurrency", "Concurrency")?.unwrap_or_else(|| "skip".to_string());
    if concurrency != "skip" && concurrency != "queue" {
        return Err("Concurrency must be skip or queue.".to_string());
    }
    rec.put_string("concurrency", &concurrency);
    rec.put_int("timeout_secs", opt_int(input, "timeout_secs", "The run timeout", 1, 86400)?.unwrap_or(3600));
    match opt_string(input, "on_failure", "On failure")? {
        Some(f) if !f.is_empty() => {
            if !valid_id(&f) {
                return Err(format!("On failure: '{}' is not an automation id.", f));
            }
            if f == id {
                return Err("An automation can't start itself when it fails.".to_string());
            }
            rec.put_string("on_failure", &f);
        }
        _ => rec.put_null("on_failure"),
    }

    let steps_in = if input.has("steps") {
        match input.get_property("steps") {
            Data::DNull => DataArray::new(),
            Data::DArray(_) => input.get_array("steps"),
            _ => return Err("Steps must be a list.".to_string()),
        }
    } else {
        DataArray::new()
    };
    if steps_in.len() > MAX_STEPS {
        return Err(format!("An automation can have at most {} steps.", MAX_STEPS));
    }
    let mut steps = DataArray::new();
    let mut seen = Vec::new();
    for i in 0..steps_in.len() {
        let step = match steps_in.get_property(i) {
            Data::DObject(_) => steps_in.get_object(i),
            _ => return Err(format!("Step {} must be an object.", i + 1)),
        };
        steps.push_object(normalize_step(i, &step, &mut seen)?);
    }
    rec.put_array("steps", steps);
    Ok((rec, needs_token))
}

/// The record as clients see it: never the token hash, only whether a
/// webhook token exists.
pub fn public_record(rec: &DataObject) -> DataObject {
    let out = rec.deep_copy();
    if out.has("trigger") {
        if let Data::DObject(_) = out.get_property("trigger") {
            let mut t = out.get_object("trigger");
            let has = t.try_get_string("token_hash").map(|h| !h.is_empty()).unwrap_or(false);
            t.remove_property("token_hash");
            if t.try_get_string("kind").unwrap_or_default() == "webhook" {
                t.put_boolean("has_token", has);
            }
        }
    }
    out
}

fn plural(n: i64, one: &str) -> String {
    if n == 1 { one.to_string() } else { format!("{} {}s", n, one) }
}

/// One line saying what starts an automation, e.g. "Every day at 02:30".
pub fn trigger_summary(t: &DataObject) -> String {
    let kind = t.try_get_string("kind").unwrap_or_default();
    match kind.as_str() {
        "manual" => "Manual (Run now)".to_string(),
        "webhook" => "Webhook".to_string(),
        "event" => {
            let app = t.try_get_string("app").unwrap_or_default();
            let ev = t.try_get_string("event").unwrap_or_default();
            if app.is_empty() || ev.is_empty() { "App event".to_string() }
            else { format!("When {} fires {}", app, ev) }
        }
        "schedule" => {
            if let Ok(c) = t.try_get_string("cron") {
                if !c.trim().is_empty() {
                    return format!("Cron {}", c.trim());
                }
            }
            let every = t.try_get_object("every").ok();
            let n = every.as_ref().and_then(|e| e.try_get_int("n").ok()).unwrap_or(1);
            let unit = every.as_ref().and_then(|e| e.try_get_string("unit").ok()).unwrap_or_default();
            let one = unit.trim_end_matches('s');
            if one.is_empty() {
                return "Schedule".to_string();
            }
            let mut s = format!("Every {}", plural(n, one));
            if let Ok(at) = t.try_get_string("at") {
                if !at.is_empty() && (one == "day" || one == "week") {
                    s += &format!(" at {}", at);
                }
            }
            s
        }
        _ => kind,
    }
}

/// The list row for an automation.
pub fn summary(rec: &DataObject) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("id", &rec.try_get_string("id").unwrap_or_default());
    o.put_string("name", &rec.try_get_string("name").unwrap_or_default());
    o.put_boolean("enabled", rec.try_get_boolean("enabled").unwrap_or(false));
    let t = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
    o.put_string("trigger_kind", &t.try_get_string("kind").unwrap_or_default());
    o.put_string("trigger", &trigger_summary(&t));
    o.put_int("steps", rec.try_get_array("steps").map(|a| a.len() as i64).unwrap_or(0));
    o.put_int("updated", rec.try_get_int("updated").unwrap_or(0));
    let id = rec.try_get_string("id").unwrap_or_default();
    match last_run(&id) {
        Some(r) => {
            let mut lr = DataObject::new();
            lr.put_string("id", &r.try_get_string("id").unwrap_or_default());
            lr.put_string("status", &r.try_get_string("status").unwrap_or_default());
            match r.try_get_int("finished") {
                Ok(f) => lr.put_int("finished", f),
                Err(_) => lr.put_null("finished"),
            }
            o.put_object("last_run", lr);
        }
        None => o.put_null("last_run"),
    }
    match crate::automations::engine::arm::next_run_of(&id) {
        Some(t) => o.put_int("next_run", t),
        None => o.put_null("next_run"),
    }
    match crate::automations::engine::arm::arm_error(&id) {
        Some(e) => o.put_string("arm_error", &e),
        None => o.put_null("arm_error"),
    }
    o
}

// ---- webhook tokens: 32 random bytes, base64url; only a SHA-256 is kept ----

pub fn b64url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut s = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        let chars = chunk.len() + 1;
        for i in 0..chars {
            s.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    s
}

pub fn sha256_hex(s: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn new_token() -> Result<String, String> {
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).map_err(|e| format!("Could not make a random token: {}", e))?;
    Ok(b64url(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }

    fn rec(json: &str) -> Result<(DataObject, bool), String> {
        init();
        normalize(&DataObject::from_string(json), None, "admin", 1000, false)
    }

    #[test]
    fn a_manual_automation_gets_defaults() {
        let (r, tok) = rec(r#"{"name":" Nightly ","steps":[{"id":"s1","kind":"command","params":{"lib":"app"}}]}"#).unwrap();
        assert!(!tok);
        assert_eq!(r.get_string("name"), "Nightly");
        assert_eq!(r.get_string("owner"), "admin");
        assert_eq!(r.get_object("trigger").get_string("kind"), "manual");
        assert_eq!(r.get_string("concurrency"), "skip");
        let s = r.get_array("steps").get_object(0);
        assert_eq!(s.get_int("timeout_secs"), 300);
        assert_eq!(s.get_object("params").get_string("lib"), "app");
        assert!(valid_id(&r.get_string("id")));
    }

    #[test]
    fn bad_ids_and_kinds_name_the_step() {
        for bad in ["../x", "a/b", ""] {
            let e = rec(&format!(r#"{{"name":"x","steps":[{{"id":"{}","kind":"command"}}]}}"#, bad)).unwrap_err();
            assert!(e.starts_with("Step 1"), "{}", e);
        }
        let e = rec(r#"{"name":"x","steps":[{"id":"s1","kind":"command"},{"id":"s2","name":"Go","kind":"bogus"}]}"#).unwrap_err();
        assert!(e.contains("Step 2 (s2) \"Go\"") && e.contains("bogus"), "{}", e);
        assert!(rec(r#"{"name":"x","on_failure":"../y"}"#).is_err());
        assert!(rec(r#"{"name":"x","trigger":{"kind":"sometimes"}}"#).is_err());
        assert!(rec(r#"{"name":""}"#).is_err());
    }

    #[test]
    fn webhook_hash_is_never_taken_from_input() {
        let (r, tok) = rec(r#"{"name":"x","trigger":{"kind":"webhook","token_hash":"evil"}}"#).unwrap();
        assert!(tok);
        assert!(!r.get_object("trigger").has("token_hash"));
        let mut prev = r.deep_copy();
        let mut t = prev.get_object("trigger");
        t.put_string("token_hash", "abc");
        prev.put_object("trigger", t);
        let (r2, tok2) = normalize(&DataObject::from_string(r#"{"name":"x","trigger":{"kind":"webhook"}}"#),
                                   Some(&prev), "admin", 2000, false).unwrap();
        assert!(!tok2);
        assert_eq!(r2.get_object("trigger").get_string("token_hash"), "abc");
        assert_eq!(r2.get_int("created"), 1000);
        let pubr = public_record(&r2);
        assert!(!pubr.get_object("trigger").has("token_hash"));
        assert!(pubr.get_object("trigger").get_boolean("has_token"));
    }

    #[test]
    fn tokens_and_hashes() {
        assert_eq!(b64url(b"\xfb\xff"), "-_8");
        assert_eq!(sha256_hex("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let t = new_token().unwrap();
        assert_eq!(t.len(), 43);
        assert_ne!(t, new_token().unwrap());
    }

    #[test]
    fn summaries_read_like_sentences() {
        init();
        let t = DataObject::from_string(r#"{"kind":"schedule","every":{"n":1,"unit":"days"},"at":"02:30"}"#);
        assert_eq!(trigger_summary(&t), "Every day at 02:30");
        let t = DataObject::from_string(r#"{"kind":"schedule","every":{"n":2,"unit":"hours"}}"#);
        assert_eq!(trigger_summary(&t), "Every 2 hours");
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["automation", "regenerate_token", "nn_sessionid"] {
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
        let arg_0: Data = o.get_property("automation");
        let arg_1: Data = o.get_property("regenerate_token");
        let arg_2: String = o.get_string("nn_sessionid");
        save(arg_0, arg_1, arg_2)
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

pub fn save(automation: Data, regenerate_token: Data, nn_sessionid: String) -> DataObject {
// Create (no id) or replace (the id of a stored automation). The caller
// becomes the owner: runs execute with the owner's permissions.
let user = session_user(&nn_sessionid);
if user.is_empty() {
    return reply_err("Sign in to save an automation: it runs with the permissions of the person who saves it.");
}
let input = match automation {
    Data::DObject(r) => DataObject::get(r),
    Data::DString(s) => match DataObject::try_from_string(&s) {
        Ok(o) => o,
        Err(_) => return reply_err("The automation is not valid JSON."),
    },
    _ => return reply_err("Send the automation to save."),
};
let previous = if input.has("id") {
    match input.get_property("id") {
        Data::DNull => None,
        Data::DString(id) => {
            if !valid_id(&id) {
                return reply_err(&format!("'{}' is not a valid automation id.", id));
            }
            match load_automation(&id) {
                Ok(p) => Some(p),
                Err(e) => return reply_err(&e),
            }
        }
        _ => return reply_err("The id must be text."),
    }
} else {
    None
};
let (mut rec, needs_token) = match normalize(&input, previous.as_ref(), &user, now_ms(), flag(&regenerate_token)) {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
// Everything that must hold on this instance: commands, step kinds,
// peers, secrets, step references, the trigger's own fields.
let problems = crate::automations::engine::check::validate(
    &rec, &crate::automations::engine::check::view_of_instance(), &crate::automations::engine::check::cron_check);
if !problems.is_empty() {
    let mut o = reply_err(&problems.join(" "));
    let mut a = DataArray::new();
    for p in &problems {
        a.push_string(p);
    }
    o.put_array("problems", a);
    return o;
}
let mut token = String::new();
if needs_token {
    token = match new_token() {
        Ok(t) => t,
        Err(e) => return reply_err(&e),
    };
    let mut t = rec.get_object("trigger");
    t.put_string("token_hash", &sha256_hex(&token));
    rec.put_object("trigger", t);
}
if let Err(e) = store_automation(&rec) {
    return reply_err(&e);
}
let mut o = reply_obj(public_record(&rec));
// Arm (or disarm) its trigger now; a problem is reported, the save stands.
if let Err(e) = crate::automations::engine::arm::arm_automation(&rec) {
    o.put_string("warning", &e);
}
// The webhook token is shown once, when it is made; only its hash is kept.
if !token.is_empty() {
    o.put_string("token", &token);
}
o

}
