use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;

// Templates, truthiness, redaction and validation (00-COMMON 4.3, 4.5).
// Pure: no I/O here except in `view_of_instance` and the command itself.
// The engine, save and the editor share these.

/// What a template refers to, parsed from the text between {{ and }}.
#[derive(Debug, Clone, PartialEq)]
pub enum Ref {
    Secret(String),
    /// A path from a root (trigger, steps, run, automation), split on '.'.
    Path(Vec<String>),
}

/// The {{...}} templates in a string, as (start, end, inner text), in order.
/// An unclosed {{ is not a template.
pub fn find_templates(s: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(a) = s[i..].find("{{") {
        let start = i + a;
        match s[start + 2..].find("}}") {
            Some(b) => {
                let end = start + 2 + b + 2;
                out.push((start, end, s[start + 2..end - 2].trim().to_string()));
                i = end;
            }
            None => break,
        }
    }
    out
}

pub const ROOTS: [&str; 4] = ["trigger", "steps", "run", "automation"];

/// Parses a template's inner text. Errors are sentences naming it.
pub fn parse_ref(inner: &str) -> Result<Ref, String> {
    if let Some(name) = inner.strip_prefix("secret:") {
        let name = name.trim();
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("{{{{{}}}}} is not a valid secret name.", inner));
        }
        return Ok(Ref::Secret(name.to_string()));
    }
    let parts: Vec<String> = inner.split('.').map(|p| p.trim().to_string()).collect();
    if parts.iter().any(|p| p.is_empty()) || !ROOTS.contains(&parts[0].as_str()) {
        return Err(format!(
            "{{{{{}}}}} is not a template this app knows. Use trigger.…, steps.<step id>.…, run.id, automation.name or secret:<name>.",
            inner
        ));
    }
    if parts[0] == "steps" && parts.len() < 2 {
        return Err(format!("{{{{{}}}}} needs a step id: steps.<step id>.….", inner));
    }
    Ok(Ref::Path(parts))
}

/// Looks a path up in the context. A missing key or index is an error
/// naming the path, never an empty value.
pub fn lookup(ctx: &DataObject, parts: &[String]) -> Result<Data, String> {
    let mut cur = Data::DObject(ctx.data_ref);
    let mut walked = String::new();
    for p in parts {
        let next = match &cur {
            Data::DObject(_) => {
                let o = cur.object();
                if o.has(p) { Some(o.get_property(p)) } else { None }
            }
            Data::DArray(_) => {
                let a = cur.array();
                match p.parse::<usize>() {
                    Ok(i) if i < a.len() => Some(a.get_property(i)),
                    _ => None,
                }
            }
            _ => None,
        };
        match next {
            Some(n) => {
                if !walked.is_empty() { walked.push('.'); }
                walked.push_str(p);
                cur = n;
            }
            None => {
                let whole = parts.join(".");
                return Err(if walked.is_empty() {
                    format!("{{{{{}}}}} has no value here.", whole)
                } else {
                    format!("{{{{{}}}}} has no value: {} has no '{}'.", whole, walked, p)
                });
            }
        }
    }
    Ok(cur)
}

/// A value as it reads inside text: strings as they are, everything else
/// as JSON.
pub fn stringify(d: &Data) -> String {
    match d {
        Data::DString(s) => s.clone(),
        Data::DInt(i) => i.to_string(),
        Data::DFloat(f) => f.to_string(),
        Data::DBoolean(b) => b.to_string(),
        Data::DNull => "null".to_string(),
        Data::DObject(_) => d.object().to_string(),
        Data::DArray(_) => d.array().to_string(),
        _ => Data::as_string(d.clone()),
    }
}

/// A resolved value that owns its object or array, so nothing it points
/// at can be collected while it is held (ndata frees an object once no
/// handle is left). `data()` is valid while the Slot lives; store it with
/// set_property / push_property, which take their own reference.
pub enum Slot {
    O(DataObject),
    A(DataArray),
    V(Data),
}

impl Slot {
    pub fn data(&self) -> Data {
        match self {
            Slot::O(o) => Data::DObject(o.data_ref),
            Slot::A(a) => Data::DArray(a.data_ref),
            Slot::V(d) => d.clone(),
        }
    }
    /// A copy of an object or array value, owned by the Slot.
    pub fn copy_of(d: &Data) -> Slot {
        match d {
            Data::DObject(_) => Slot::O(d.object().deep_copy()),
            Data::DArray(_) => Slot::A(d.array().deep_copy()),
            other => Slot::V(other.clone()),
        }
    }
}

/// Resolves the templates in a value (00-COMMON 4.3). A template that is the
/// whole string keeps its JSON type; inside other text it is stringified.
/// Objects and arrays are resolved recursively into new copies. `secret`
/// gives a secret's value by name.
pub fn resolve(template: &Data, ctx: &DataObject, secret: &dyn Fn(&str) -> Result<String, String>) -> Result<Slot, String> {
    match template {
        Data::DString(s) => {
            let ts = find_templates(s);
            if ts.is_empty() {
                return Ok(Slot::V(template.clone()));
            }
            let value = |inner: &str| -> Result<Slot, String> {
                match parse_ref(inner)? {
                    Ref::Secret(n) => Ok(Slot::V(Data::DString(secret(&n)?))),
                    Ref::Path(p) => Ok(Slot::copy_of(&lookup(ctx, &p)?)),
                }
            };
            if ts.len() == 1 && ts[0].0 == 0 && ts[0].1 == s.len() {
                return value(&ts[0].2);
            }
            let mut out = String::new();
            let mut last = 0;
            for (a, b, inner) in ts {
                out.push_str(&s[last..a]);
                out.push_str(&stringify(&value(&inner)?.data()));
                last = b;
            }
            out.push_str(&s[last..]);
            Ok(Slot::V(Data::DString(out)))
        }
        Data::DObject(_) => {
            let src = template.object();
            let mut o = DataObject::new();
            for (k, v) in src.objects() {
                let r = resolve(&v, ctx, secret)?;
                o.set_property(&k, r.data());
            }
            Ok(Slot::O(o))
        }
        Data::DArray(_) => {
            let src = template.array();
            let mut a = DataArray::new();
            for v in src.objects() {
                let r = resolve(&v, ctx, secret)?;
                a.push_property(r.data());
            }
            Ok(Slot::A(a))
        }
        other => Ok(Slot::V(other.clone())),
    }
}

/// `when` is true unless it is false, 0, null, "" or "false".
pub fn truthy(d: &Data) -> bool {
    match d {
        Data::DBoolean(b) => *b,
        Data::DInt(i) => *i != 0,
        Data::DFloat(f) => *f != 0.0,
        Data::DNull => false,
        Data::DString(s) => !(s.is_empty() || s == "false"),
        _ => true,
    }
}

/// Every template in a value (strings inside objects and arrays too).
pub fn templates_in(d: &Data, out: &mut Vec<String>) {
    match d {
        Data::DString(s) => {
            for (_, _, inner) in find_templates(s) {
                out.push(inner);
            }
        }
        Data::DObject(_) => {
            for (_, v) in d.object().objects() {
                templates_in(&v, out);
            }
        }
        Data::DArray(_) => {
            for v in d.array().objects() {
                templates_in(&v, out);
            }
        }
        _ => {}
    }
}

/// The secret names a value's templates use, without duplicates.
pub fn secret_names(d: &Data) -> Vec<String> {
    let mut all = Vec::new();
    templates_in(d, &mut all);
    let mut out: Vec<String> = Vec::new();
    for t in all {
        if let Ok(Ref::Secret(n)) = parse_ref(&t) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

pub fn b64std(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                s.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Percent-encoding as encodeURIComponent does it.
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => out.push(b as char),
            _ => out += &format!("%{:02X}", b),
        }
    }
    out
}

/// base64url without padding.
pub fn b64url_nopad(bytes: &[u8]) -> String {
    crate::automations::automations::save::b64url(bytes)
}

/// Percent-encoding of everything but the RFC 3986 unreserved characters
/// (stricter than url_encode: also ! * ' ( ) ).
pub fn url_encode_strict(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { out.push(b as char); } else { out += &format!("%{:02X}", b); }
    }
    out
}

pub const MASK: &str = "••••";

/// What a hidden secret reads as: ••••(name), or •••• without a name.
pub fn mask_label(name: &str) -> String {
    if name.is_empty() { MASK.to_string() } else { format!("{}({})", MASK, name) }
}

/// THE redaction (shared by the engine, the script runner and the HTTP
/// step): every form a secret value (4 characters or more) can take in
/// text, paired with what replaces it, longest first so a secret inside
/// another is still hidden. Forms: as is, base64 (with and without
/// padding), base64url, URL-encoded (two alphabets, %20 and +), and as it
/// appears inside JSON text.
pub fn redaction_needles(secrets: &[(String, String)]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for (name, value) in secrets {
        if value.chars().count() < 4 {
            continue;
        }
        let label = mask_label(name).into_bytes();
        let b64 = b64std(value.as_bytes());
        let mut forms = vec![value.clone(), b64.trim_end_matches('=').to_string(), b64.clone(),
                             b64url_nopad(value.as_bytes())];
        for enc in [url_encode(value), url_encode_strict(value)] {
            forms.push(enc.replace("%20", "+"));
            forms.push(enc);
        }
        let mut tmp = DataObject::new();
        tmp.put_string("v", value);
        let js = tmp.to_string();
        if let (Some(a), Some(b)) = (js.find(":\""), js.rfind('"')) {
            if b > a + 2 {
                forms.push(js[a + 2..b].to_string());
            }
        }
        for f in forms {
            if f.len() >= 4 && !out.iter().any(|(n, _)| n.as_slice() == f.as_bytes()) {
                out.push((f.into_bytes(), label.clone()));
            }
        }
    }
    out.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    out
}

fn find_from(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() || from > hay.len() - needle.len() {
        return None;
    }
    let mut i = from;
    while i + needle.len() <= hay.len() {
        if hay[i] == needle[0] && &hay[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `redaction_needles` applied to bytes (for streams and logs).
pub fn redact_bytes(input: &[u8], needles: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let mut cur = input.to_vec();
    for (n, label) in needles {
        if find_from(&cur, n, 0).is_none() {
            continue;
        }
        let mut out = Vec::with_capacity(cur.len());
        let mut i = 0;
        while let Some(p) = find_from(&cur, n, i) {
            out.extend_from_slice(&cur[i..p]);
            out.extend_from_slice(label);
            i = p + n.len();
        }
        out.extend_from_slice(&cur[i..]);
        cur = out;
    }
    cur
}

/// Replaces every form of every secret in text with ••••(name) (or ••••
/// when the name is empty).
pub fn redact(text: &str, secrets: &[(String, String)]) -> String {
    let needles = redaction_needles(secrets);
    if needles.is_empty() {
        return text.to_string();
    }
    String::from_utf8_lossy(&redact_bytes(text.as_bytes(), &needles)).to_string()
}

/// `redact` applied to every string in a value (and object keys), into a
/// new copy.
pub fn redact_data(d: &Data, secrets: &[(String, String)]) -> Slot {
    if secrets.is_empty() {
        return Slot::copy_of(d);
    }
    match d {
        Data::DString(s) => Slot::V(Data::DString(redact(s, secrets))),
        Data::DObject(_) => {
            let mut o = DataObject::new();
            for (k, v) in d.object().objects() {
                let r = redact_data(&v, secrets);
                o.set_property(&redact(&k, secrets), r.data());
            }
            Slot::O(o)
        }
        Data::DArray(_) => {
            let mut a = DataArray::new();
            for v in d.array().objects() {
                let r = redact_data(&v, secrets);
                a.push_property(r.data());
            }
            Slot::A(a)
        }
        other => Slot::V(other.clone()),
    }
}

/// What validation checks an automation against: what exists on this
/// instance. `None` means "not known here" (e.g. no vault yet).
pub struct View {
    /// lib.ctl.cmd of every command in the store.
    pub commands: Vec<String>,
    /// Step kinds whose control has the command the engine calls.
    pub step_kinds: Vec<String>,
    /// Peer ids, when the Peers app runs here.
    pub peers: Option<Vec<String>>,
    /// Secret names, when this instance has a vault.
    pub secrets: Option<Vec<String>>,
    /// Ids of the automations on this instance.
    pub automations: Vec<String>,
    /// Schedules may use the seconds unit (test instances only).
    pub allow_seconds: bool,
}

fn step_name(i: usize, s: &DataObject) -> String {
    let id = s.try_get_string("id").unwrap_or_default();
    let name = s.try_get_string("name").unwrap_or_default();
    let mut l = format!("Step {} ({})", i + 1, id);
    if !name.trim().is_empty() {
        l += &format!(" \"{}\"", name.trim());
    }
    l
}

/// "HH:MM" with 0-23 and 0-59.
pub fn parse_hhmm(s: &str) -> Option<(u32, u32)> {
    let (h, m) = s.split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return None;
    }
    let h: u32 = h.parse().ok()?;
    let m: u32 = m.parse().ok()?;
    if h < 24 && m < 60 { Some((h, m)) } else { None }
}

/// Checks a normalized automation record (00-COMMON 4.3 "Validation").
/// Returns the problems, each a sentence naming the step; empty = valid.
/// Cron syntax is checked by the scheduler's parser, passed in as `cron_ok`.
pub fn validate(rec: &DataObject, view: &View, cron_ok: &dyn Fn(&str) -> Result<(), String>) -> Vec<String> {
    let mut problems = Vec::new();
    let own_id = rec.try_get_string("id").unwrap_or_default();

    // The trigger's own fields.
    let t = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
    match t.try_get_string("kind").unwrap_or_default().as_str() {
        "schedule" => {
            let tz = t.try_get_string("tz").unwrap_or_else(|_| "local".to_string());
            if tz != "local" {
                problems.push(format!("Schedules run in this device's local time; the time zone '{}' isn't supported.", tz));
            }
            let cron = t.try_get_string("cron").unwrap_or_default();
            if !cron.trim().is_empty() {
                if let Err(e) = cron_ok(cron.trim()) {
                    problems.push(format!("The schedule's cron line: {}", e));
                }
            } else {
                match t.try_get_object("every") {
                    Ok(e) => {
                        let n = e.try_get_int("n").unwrap_or(0);
                        let unit = e.try_get_string("unit").unwrap_or_default();
                        let units: &[&str] = if view.allow_seconds {
                            &["seconds", "minutes", "hours", "days", "weeks"]
                        } else {
                            &["minutes", "hours", "days", "weeks"]
                        };
                        if n < 1 || n > 1000 {
                            problems.push("The schedule repeats every n units: n must be 1 to 1000.".to_string());
                        }
                        if !units.contains(&unit.as_str()) {
                            problems.push(format!("The schedule's unit must be one of {}.", units.join(", ")));
                        }
                        let at = t.try_get_string("at").unwrap_or_default();
                        if !at.is_empty() {
                            if unit != "days" && unit != "weeks" {
                                problems.push("A time of day (at) only goes with days or weeks.".to_string());
                            } else if parse_hhmm(&at).is_none() {
                                problems.push(format!("The time of day '{}' must be HH:MM (00:00 to 23:59).", at));
                            }
                        }
                    }
                    Err(_) => problems.push("A schedule needs every {n, unit} or a cron line.".to_string()),
                }
            }
        }
        "webhook" => {
            if t.has("allow_get") && !matches!(t.get_property("allow_get"), Data::DBoolean(_) | Data::DNull) {
                problems.push("The webhook's allow_get must be true or false.".to_string());
            }
        }
        "event" => {
            let app = t.try_get_string("app").unwrap_or_default();
            let ev = t.try_get_string("event").unwrap_or_default();
            if app.trim().is_empty() || ev.trim().is_empty() {
                problems.push("An event trigger needs the app and the event name.".to_string());
            }
            if t.has("match") {
                match t.get_property("match") {
                    Data::DObject(_) | Data::DNull => {}
                    _ => problems.push("The event trigger's match must be an object.".to_string()),
                }
            }
        }
        _ => {}
    }

    if let Ok(f) = rec.try_get_string("on_failure") {
        if !f.is_empty() && !view.automations.contains(&f) {
            problems.push(format!("On failure: there is no automation with id {}.", f));
        }
        if f == own_id {
            problems.push("An automation can't start itself when it fails.".to_string());
        }
    }

    let steps = rec.try_get_array("steps").unwrap_or_else(|_| DataArray::new());
    let ids: Vec<String> = (0..steps.len())
        .map(|i| steps.get_object(i).try_get_string("id").unwrap_or_default())
        .collect();
    for i in 0..steps.len() {
        let s = steps.get_object(i);
        let label = step_name(i, &s);
        let kind = s.try_get_string("kind").unwrap_or_default();
        if !view.step_kinds.contains(&kind) {
            problems.push(format!("{}: {} steps aren't available on this instance.", label, kind));
        }
        let params = s.try_get_object("params").unwrap_or_else(|_| DataObject::new());
        let peer = s.try_get_string("peer").unwrap_or_default();
        if !peer.is_empty() {
            match &view.peers {
                None => problems.push(format!("{}: it runs on another peer, but the Peers app isn't running here.", label)),
                Some(ps) => {
                    if !ps.contains(&peer) {
                        problems.push(format!("{}: {} is not a peer of this device.", label, peer));
                    }
                }
            }
        }
        if kind == "command" {
            let lib = params.try_get_string("lib").unwrap_or_default();
            let ctl = params.try_get_string("ctl").unwrap_or_default();
            let cmd = params.try_get_string("cmd").unwrap_or_default();
            if lib.is_empty() || ctl.is_empty() || cmd.is_empty() {
                problems.push(format!("{}: a command step needs lib, ctl and cmd.", label));
            } else if [&lib, &ctl, &cmd].iter().any(|x| x.contains("{{")) {
                problems.push(format!("{}: lib, ctl and cmd can't be templates.", label));
            } else if peer.is_empty() && !view.commands.contains(&format!("{}.{}.{}", lib, ctl, cmd)) {
                problems.push(format!("{}: there is no command {}.{}.{} on this instance.", label, lib, ctl, cmd));
            }
            if params.has("params") {
                match params.get_property("params") {
                    Data::DObject(_) | Data::DNull => {}
                    _ => problems.push(format!("{}: the command's params must be an object.", label)),
                }
            }
        }

        let literal = |k: &str| params.try_get_string(k).ok().filter(|v| !v.contains("{{"));
        if kind == "script" {
            let shells = crate::automations::scripts::run::SHELLS;
            let shell = literal("shell").unwrap_or_default();
            if !shell.is_empty() && !shells.contains(&shell.as_str()) {
                problems.push(format!("{}: '{}' is not a shell this app knows ({}).", label, shell, shells.join(", ")));
            }
            if shell == "none" {
                let ok = match params.try_get_property("argv") {
                    Ok(Data::DArray(r)) => DataArray::get(r).len() > 0,
                    Ok(Data::DString(s)) => s.contains("{{"),
                    _ => false,
                };
                if !ok {
                    problems.push(format!("{}: with shell none, the step needs argv (the program, then its arguments).", label));
                }
            } else {
                if params.try_get_string("script").map(|s| s.trim().is_empty()).unwrap_or(true) {
                    problems.push(format!("{}: a script step needs a script.", label));
                }
                // argv is only read with shell none; with a shell it would be
                // silently ignored.
                let has_argv = match params.try_get_property("argv") {
                    Ok(Data::DArray(r)) => DataArray::get(r).len() > 0,
                    Ok(Data::DString(s)) => !s.trim().is_empty(),
                    _ => false,
                };
                let shell_templated = params.try_get_string("shell").map(|s| s.contains("{{")).unwrap_or(false);
                if has_argv && !shell_templated {
                    problems.push(format!("{}: argv is only for shell none. With a shell, put the arguments in the script, or set the shell to none.", label));
                }
            }
        }
        if kind == "http" {
            let url = params.try_get_string("url").unwrap_or_default();
            if url.trim().is_empty() {
                problems.push(format!("{}: an HTTP step needs a url.", label));
            } else if !url.contains("{{") {
                if let Err(e) = crate::automations::http::request::check_url(&url) {
                    problems.push(format!("{}: {}", label, e));
                }
            }
            if let Some(m) = literal("method") {
                if !crate::automations::http::request::METHODS.contains(&m.to_uppercase().as_str()) {
                    problems.push(format!("{}: '{}' is not an HTTP method this step sends ({}).", label, m,
                        crate::automations::http::request::METHODS.join(", ")));
                }
            }
        }
        if kind == "mcp" {
            for k in ["server", "tool"] {
                if params.try_get_string(k).map(|v| v.trim().is_empty()).unwrap_or(true) {
                    problems.push(format!("{}: an MCP step needs the {}.", label, k));
                }
            }
            if params.has("args") && !matches!(params.get_property("args"), Data::DObject(_) | Data::DNull | Data::DString(_)) {
                problems.push(format!("{}: the tool's args must be an object.", label));
            }
        }

        // Templates: each must parse, refer only to earlier steps, and name
        // secrets that exist.
        let mut ts = Vec::new();
        templates_in(&Data::DObject(params.data_ref), &mut ts);
        if let Ok(w) = s.try_get_string("when") {
            for (_, _, inner) in find_templates(&w) {
                ts.push(inner);
            }
        }
        for inner in ts {
            match parse_ref(&inner) {
                Err(e) => problems.push(format!("{}: {}", label, e)),
                Ok(Ref::Secret(n)) => match &view.secrets {
                    None => problems.push(format!("{}: it uses the secret {}, but this instance has no vault yet.", label, n)),
                    Some(names) => {
                        if !names.contains(&n) {
                            problems.push(format!("{}: there is no secret named {} in the vault.", label, n));
                        }
                    }
                },
                Ok(Ref::Path(p)) => {
                    if p[0] == "steps" {
                        let target = &p[1];
                        match ids.iter().position(|x| x == target) {
                            None => problems.push(format!("{}: {{{{{}}}}} refers to a step that doesn't exist.", label, inner)),
                            Some(j) if j >= i => problems.push(format!(
                                "{}: {{{{{}}}}} refers to {}, which runs {}.",
                                label, inner, if j == i { "itself".to_string() } else { format!("step {} ({})", j + 1, target) },
                                if j == i { "now" } else { "later" }
                            )),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    problems
}

/// The View of this instance: commands from the store, step kinds whose
/// controls are in, peers when the Peers app runs, vault names when there
/// is a vault (through automations.vault.list, which never returns values).
pub fn view_of_instance() -> View {
    use crate::automations::automations::catalog::{commands_of, controls_of, has_command, libraries};
    use flowlang::datastore::DataStore;
    let store = DataStore::new();
    let mut commands = Vec::new();
    for lib in libraries() {
        for (ctl, ctl_id) in controls_of(&store, &lib) {
            for (cmd, _) in commands_of(&store, &lib, &ctl_id) {
                commands.push(format!("{}.{}.{}", lib, ctl, cmd));
            }
        }
    }
    let mut step_kinds = vec!["command".to_string(), "condition".to_string()];
    for (k, ctl, cmd) in [("script", "scripts", "run"), ("http", "http", "request"), ("mcp", "mcp", "call")] {
        if has_command("automations", ctl, cmd) {
            step_kinds.push(k.to_string());
        }
    }
    let globals = DataStore::globals();
    let mut peers = None;
    let mut allow_seconds = false;
    if globals.has("system") {
        let system = globals.get_object("system");
        if system.has("apps") && system.get_object("apps").has("peer") && system.has("users") {
            let mut ps = Vec::new();
            for (uid, _) in system.get_object("users").objects() {
                if uid.len() == 36 {
                    ps.push(uid);
                }
            }
            peers = Some(ps);
        }
        if system.has("config") {
            let c = system.get_object("config");
            allow_seconds = c.try_get_string("automations_allow_seconds").map(|v| v == "true").unwrap_or(false)
                || c.try_get_boolean("automations_allow_seconds").unwrap_or(false);
        }
    }
    let secrets = vault_names();
    let automations = all_automations().iter().map(|a| a.try_get_string("id").unwrap_or_default()).collect();
    View { commands, step_kinds, peers, secrets, automations, allow_seconds }
}

/// The names in the vault, or None when this instance has no vault
/// (automations.vault.list is not installed or fails).
pub fn vault_names() -> Option<Vec<String>> {
    use crate::automations::automations::catalog::has_command;
    if !has_command("automations", "vault", "list") {
        return None;
    }
    let r = call_command("automations", "vault", "list", DataObject::new()).ok()?;
    let entries = r.try_get_array("entries").ok()?;
    let mut out = Vec::new();
    for e in entries.objects() {
        if let Data::DObject(_) = e {
            if let Ok(n) = e.object().try_get_string("name") {
                out.push(n);
            }
        }
    }
    Some(out)
}

/// Runs a command in this process the way the HTTP route does (params cast
/// to the declared types, the reply shaped like app.service's
/// format_result) and returns the reply object. Err only when it couldn't
/// run at all; a command's own {status: "err"} comes back as Ok.
pub fn call_command(lib: &str, ctl: &str, cmd: &str, params: DataObject) -> Result<DataObject, String> {
    use crate::automations::automations::catalog::has_command;
    if !has_command(lib, ctl, cmd) {
        return Err(format!("There is no command {}.{}.{} on this instance.", lib, ctl, cmd));
    }
    let command = flowlang::command::Command::lookup(lib, ctl, cmd);
    call_prepared(&command, params)
}

/// `call_command` for a Command already looked up.
pub fn call_prepared(command: &flowlang::command::Command, params: DataObject) -> Result<DataObject, String> {
    if let Err(m) = command.try_cast_params(params.clone()) {
        let mut e = DataObject::new();
        e.put_string("status", "err");
        e.put_string("msg", &m);
        return Ok(e);
    }
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| command.execute(params)));
    match res {
        Ok(Ok(o)) => Ok(format_reply(command, o)),
        Ok(Err(e)) => {
            let env = e.to_envelope();
            let mut o = DataObject::new();
            o.put_string("status", "err");
            o.put_string("msg", &env.try_get_string("msg").unwrap_or_else(|_| "The command failed.".to_string()));
            Ok(o)
        }
        Err(p) => {
            let msg = if let Some(s) = p.downcast_ref::<String>() { s.clone() }
                else if let Some(s) = p.downcast_ref::<&str>() { s.to_string() }
                else { "The command stopped unexpectedly.".to_string() };
            Err(msg)
        }
    }
}

/// The reply shape app.service's format_result gives HTTP callers.
pub fn format_reply(command: &flowlang::command::Command, o: DataObject) -> DataObject {
    let inner_err = o.has("a") && matches!(o.get_property("a"), Data::DObject(_))
        && o.get_object("a").try_get_string("status").map(|s| s == "err").unwrap_or(false);
    if o.try_get_string("status").map(|s| s == "err").unwrap_or(false) {
        return o;
    }
    if inner_err {
        return o.get_object("a");
    }
    let mut d;
    if command.return_type == "FLAT" {
        if command.lang == "flow" && o.clone().keys().len() > 1 {
            d = o;
        } else if o.has("a") && matches!(o.get_property("a"), Data::DObject(_)) {
            d = o.get_object("a");
        } else if o.has("data") && matches!(o.get_property("data"), Data::DObject(_)) {
            d = o.get_object("data");
        } else if o.clone().keys().is_empty() {
            d = o;
        } else {
            match o.objects().into_iter().next() {
                Some((_, Data::DObject(r))) => d = DataObject::get(r),
                _ => d = DataObject::new(),
            }
        }
    } else {
        d = DataObject::new();
        let v = if o.has("a") { o.get_property("a") }
            else if o.has("data") { o.get_property("data") }
            else if o.has("msg") { o.get_property("msg") }
            else if o.clone().keys().is_empty() { Data::DNull }
            else if command.lang == "flow" && o.clone().keys().len() > 1 { Data::DObject(o.data_ref) }
            else { o.objects()[0].1.clone() };
        if command.return_type == "String" { d.set_property("msg", v); } else { d.set_property("data", v); }
    }
    if !d.has("status") {
        d.put_string("status", "ok");
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }

    fn ctx() -> DataObject {
        init();
        DataObject::from_string(r#"{
            "trigger": {"kind": "webhook", "body": {"n": 7, "who": "Ada"}},
            "steps": {"s1": {"ok": true, "ms": 12, "error": null,
                             "output": {"items": [{"name": "first"}, {"name": "second"}], "count": 2}}},
            "run": {"id": "r1"}, "automation": {"name": "Nightly", "id": "a1"}}"#)
    }

    fn no_secret(n: &str) -> Result<String, String> { Err(format!("no secret {}", n)) }

    fn r(s: &str) -> Result<Data, String> {
        // The context lives in a static-like holder for the test's duration.
        let c = ctx();
        let v = resolve(&Data::DString(s.to_string()), &c, &no_secret)?;
        let mut h = DataObject::new();
        h.set_property("v", v.data());
        Ok(h.get_property("v"))
    }

    #[test]
    fn nested_paths_and_array_indexes() {
        assert_eq!(r("{{steps.s1.output.items.0.name}}").unwrap().string(), "first");
        assert_eq!(r("{{ steps.s1.output.items.1.name }}").unwrap().string(), "second");
        assert_eq!(r("Hi {{trigger.body.who}} ({{run.id}})").unwrap().string(), "Hi Ada (r1)");
    }

    #[test]
    fn a_missing_path_is_an_error_naming_it() {
        let e = r("{{steps.s1.output.items.5.name}}").unwrap_err();
        assert!(e.contains("steps.s1.output.items.5.name") && e.contains("'5'"), "{}", e);
        let e = r("x {{trigger.nope}}").unwrap_err();
        assert!(e.contains("trigger.nope"), "{}", e);
        assert!(r("{{weather.today}}").unwrap_err().contains("weather.today"));
    }

    #[test]
    fn a_whole_string_template_keeps_its_type() {
        assert_eq!(r("{{steps.s1.ms}}").unwrap().int(), 12);
        assert!(r("{{steps.s1.ok}}").unwrap().boolean());
        assert!(r("{{steps.s1.error}}").unwrap().is_null());
        assert!(r("{{steps.s1.output.items}}").unwrap().is_array());
        // Inside text it is stringified.
        assert_eq!(r("took {{steps.s1.ms}} ms").unwrap().string(), "took 12 ms");
        assert_eq!(r("{{steps.s1.ms}} ").unwrap().string(), "12 ");
    }

    #[test]
    fn templates_inside_nested_objects_and_arrays() {
        init();
        let t = DataObject::from_string(r#"{"a": {"b": ["{{trigger.body.n}}", "n={{trigger.body.n}}", 3]}, "c": "{{automation.name}}"}"#);
        let out = resolve(&Data::DObject(t.data_ref), &ctx(), &no_secret).unwrap().data().object();
        let b = out.get_object("a").get_array("b");
        assert_eq!(b.get_int(0), 7);
        assert_eq!(b.get_string(1), "n=7");
        assert_eq!(b.get_int(2), 3);
        assert_eq!(out.get_string("c"), "Nightly");
        // The template itself is untouched.
        assert_eq!(t.get_object("a").get_array("b").get_string(0), "{{trigger.body.n}}");
    }

    #[test]
    fn secrets_resolve_through_the_given_function() {
        let s = |n: &str| if n == "pg" { Ok("hunter22".to_string()) } else { Err(format!("There is no secret named {}.", n)) };
        let v = resolve(&Data::DString("pw={{secret:pg}}".into()), &ctx(), &s).unwrap();
        assert_eq!(v.data().string(), "pw=hunter22");
        assert!(resolve(&Data::DString("{{secret:nope}}".into()), &ctx(), &s).is_err());
        init();
        let t = DataObject::from_string(r#"{"env": {"A": "{{secret:pg}}", "B": "{{secret:x_1}}"}, "c": "{{secret:pg}}"}"#);
        let mut names = secret_names(&Data::DObject(t.data_ref));
        names.sort();
        assert_eq!(names, vec!["pg".to_string(), "x_1".to_string()]);
    }

    #[test]
    fn when_falsy_values() {
        for (v, want) in [(Data::DBoolean(false), false), (Data::DInt(0), false), (Data::DNull, false),
                          (Data::DString("".into()), false), (Data::DString("false".into()), false),
                          (Data::DFloat(0.0), false), (Data::DBoolean(true), true), (Data::DInt(2), true),
                          (Data::DString("no".into()), true), (Data::DString("0".into()), true)] {
            assert_eq!(truthy(&v), want, "{:?}", v);
        }
    }

    #[test]
    fn redaction_in_all_three_encodings() {
        let s = vec![("pg".to_string(), "p@ss word/1".to_string()), ("short".to_string(), "abc".to_string())];
        let text = format!("raw p@ss word/1, b64 {}, url {}, form {}, abc stays",
            b64std(b"p@ss word/1"), url_encode("p@ss word/1"), url_encode("p@ss word/1").replace("%20", "+"));
        let out = redact(&text, &s);
        assert!(!out.contains("p@ss word/1") && !out.contains(&b64std(b"p@ss word/1")) && !out.contains("p%40ss"), "{}", out);
        assert_eq!(out.matches("••••(pg)").count(), 4, "{}", out);
        assert!(out.contains("abc stays"), "values under 4 characters are never redacted");
        assert_eq!(b64std(b"hello"), "aGVsbG8=");
        // In JSON text a value with a quote is escaped; that form is hidden too.
        init();
        let q = vec![("q".to_string(), "a\"bcd".to_string())];
        let mut o = DataObject::new();
        o.put_string("x", "a\"bcd");
        assert!(!redact(&o.to_string(), &q).contains("bcd"));
        let d = redact_data(&Data::DObject(o.data_ref), &q).data().object();
        assert_eq!(d.get_string("x"), "••••(q)");
    }

    fn view() -> View {
        View {
            commands: vec!["app.app.deviceid".into()],
            step_kinds: vec!["command".into(), "condition".into()],
            peers: None,
            secrets: Some(vec!["pg".into()]),
            automations: vec!["a1".into(), "other".into()],
            allow_seconds: false,
        }
    }

    fn check(json: &str) -> Vec<String> {
        init();
        validate(&DataObject::from_string(json), &view(), &|_| Ok(()))
    }

    #[test]
    fn a_forward_step_reference_is_refused() {
        let p = check(r#"{"id":"a1","trigger":{"kind":"manual"},"steps":[
            {"id":"s1","kind":"command","params":{"lib":"app","ctl":"app","cmd":"deviceid","params":{"x":"{{steps.s2.ok}}"}}},
            {"id":"s2","kind":"condition","when":"{{steps.s1.ok}}","params":{}},
            {"id":"s3","kind":"condition","when":"{{steps.s3.ok}} {{steps.zz.ok}}","params":{}}]}"#);
        assert_eq!(p.len(), 3, "{:?}", p);
        assert!(p[0].starts_with("Step 1 (s1)") && p[0].contains("later"), "{:?}", p);
        assert!(p[1].starts_with("Step 3 (s3)") && p[1].contains("itself"), "{:?}", p);
        assert!(p[2].contains("doesn't exist"), "{:?}", p);
    }

    #[test]
    fn unknown_commands_kinds_peers_and_secrets_are_named() {
        let p = check(r#"{"id":"a1","trigger":{"kind":"manual"},"on_failure":"gone","steps":[
            {"id":"s1","kind":"command","params":{"lib":"app","ctl":"app","cmd":"nope"}},
            {"id":"s2","kind":"script","params":{"script":"echo"}},
            {"id":"s3","kind":"command","peer":"p1","params":{"lib":"x","ctl":"y","cmd":"z"}},
            {"id":"s4","kind":"condition","when":"{{secret:missing}} {{secret:pg}}","params":{}}]}"#);
        let all = p.join("\n");
        for want in ["On failure", "Step 1 (s1): there is no command app.app.nope", "Step 2 (s2): script steps",
                     "Step 3 (s3): it runs on another peer", "Step 4 (s4): there is no secret named missing"] {
            assert!(all.contains(want), "missing {:?} in {}", want, all);
        }
        assert_eq!(p.len(), 5, "{}", all);
    }

    #[test]
    fn schedules_are_checked() {
        assert!(check(r#"{"trigger":{"kind":"schedule","every":{"n":1,"unit":"days"},"at":"02:30"},"steps":[]}"#).is_empty());
        assert_eq!(check(r#"{"trigger":{"kind":"schedule","every":{"n":0,"unit":"fortnights"},"at":"25:00"},"steps":[]}"#).len(), 3);
        assert_eq!(check(r#"{"trigger":{"kind":"schedule","every":{"n":5,"unit":"seconds"}},"steps":[]}"#).len(), 1);
        assert_eq!(check(r#"{"trigger":{"kind":"event","app":"camera"},"steps":[]}"#).len(), 1);
    }
}

/// Cron syntax check used by validate(); the scheduler (Phase 3) owns the
/// parser.
pub fn cron_check(line: &str) -> Result<(), String> {
    crate::automations::engine::arm::check_cron(line)
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["automation"] {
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
        check(arg_0)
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

pub fn check(automation: Data) -> DataObject {
// Checks an automation without saving it: its shape (as save normalizes
// it) and everything validate() looks at on this instance.
let input = match automation {
    Data::DObject(r) => DataObject::get(r),
    Data::DString(s) => match DataObject::try_from_string(&s) {
        Ok(o) => o,
        Err(_) => return reply_err("The automation is not valid JSON."),
    },
    _ => return reply_err("Send the automation to check."),
};
let mut problems = DataArray::new();
match crate::automations::automations::save::normalize(&input, None, "check", now_ms(), false) {
    Err(e) => problems.push_string(&e),
    Ok((mut rec, _)) => {
        // Keep the id it was sent with, so on_failure and self-references
        // are judged against the real automation.
        if let Ok(id) = input.try_get_string("id") {
            if valid_id(&id) {
                rec.put_string("id", &id);
            }
        }
        for p in validate(&rec, &view_of_instance(), &cron_check) {
            problems.push_string(&p);
        }
    }
}
let mut o = DataObject::new();
o.put_boolean("valid", problems.len() == 0);
o.put_array("problems", problems);
reply_obj(o)

}
