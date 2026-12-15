use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;

/// How many steps a sentence names before "… and N more steps".
pub const SENTENCE_STEPS: usize = 3;

/// Plain names for the output fields people pick from (the value picker uses
/// the same words).
pub fn field_label(f: &str) -> Option<&'static str> {
    Some(match f {
        "ok" => "Worked",
        "ms" => "Took",
        "error" => "Error",
        "stdout" => "Output text",
        "stderr" => "Errors text",
        "exit_code" => "Exit code",
        "timed_out" => "Ran out of time",
        "http_status" => "Answer",
        "json" => "Answer data",
        "body_text" => "Answer text",
        "headers" => "Answer headers",
        "up" => "Is up",
        "down" => "Is down",
        "online" => "Is online",
        "offline" => "Is offline",
        "any_over" => "A disk is over the limit",
        "none_over" => "No disk is over the limit",
        "over" => "Disks over the limit",
        "value" => "Value",
        _ => return None,
    })
}

fn hh_mm(at: &str) -> String {
    // "02:30" -> "2:30"; anything else unchanged.
    match at.split_once(':') {
        Some((h, m)) if h.len() == 2 && h.starts_with('0') && h != "00" => format!("{}:{}", &h[1..], m),
        _ => at.to_string(),
    }
}

fn plural_unit(n: i64, one: &str) -> String {
    if n == 1 { one.to_string() } else { format!("{} {}s", n, one) }
}

/// "Every day at 2:00", "When you press Run", ...
pub fn trigger_phrase(t: &DataObject) -> String {
    match t.try_get_string("kind").unwrap_or_default().as_str() {
        "manual" => "When you press Run".to_string(),
        "webhook" => "When another program calls its web address".to_string(),
        "event" => {
            let app = t.try_get_string("app").unwrap_or_default();
            let ev = t.try_get_string("event").unwrap_or_default();
            if app.is_empty() || ev.is_empty() {
                "When something happens in Newbound".to_string()
            } else {
                let mut c = app.chars();
                let app = match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => app };
                format!("When {} says {}", app, ev)
            }
        }
        "schedule" => {
            if let Ok(c) = t.try_get_string("cron") {
                if !c.trim().is_empty() {
                    return format!("On the schedule {}", c.trim());
                }
            }
            let every = t.try_get_object("every").ok();
            let n = every.as_ref().and_then(|e| e.try_get_int("n").ok()).unwrap_or(1).max(1);
            let unit = every.as_ref().and_then(|e| e.try_get_string("unit").ok()).unwrap_or_default();
            let one = unit.trim_end_matches('s');
            if one.is_empty() {
                return "On a schedule".to_string();
            }
            let mut s = format!("Every {}", plural_unit(n, one));
            if let Ok(at) = t.try_get_string("at") {
                if !at.is_empty() && (one == "day" || one == "week") {
                    s += &format!(" at {}", hh_mm(&at));
                }
            }
            s
        }
        _ => "When it starts".to_string(),
    }
}

fn last_segment(p: &str) -> String {
    let t = p.trim_end_matches(|c| c == '/' || c == '\\');
    let seg = t.rsplit(|c| c == '/' || c == '\\').next().unwrap_or(t);
    if seg.is_empty() { p.to_string() } else { seg.to_string() }
}

fn has_template(s: &str) -> bool {
    s.contains("{{")
}

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split(|c| c == '/' || c == '?' || c == '#').next().unwrap_or(rest).to_string()
}

/// The plain words for a `when` / condition template such as
/// `{{steps.s1.output.down}}`: "<step name> › Is down".
pub fn plain_value(when: &str, steps: &DataArray) -> String {
    let w = when.trim();
    let inner = w.strip_prefix("{{").and_then(|x| x.strip_suffix("}}")).map(|x| x.trim());
    let path = match inner {
        Some(p) if !p.contains("{{") => p,
        _ => return "a value".to_string(),
    };
    let parts: Vec<&str> = path.split('.').collect();
    if parts.len() >= 3 && parts[0] == "steps" {
        let sid = parts[1];
        let name = steps.objects().iter().map(|s| s.object())
            .find(|s| s.try_get_string("id").unwrap_or_default() == sid)
            .map(|s| step_label(&s))
            .unwrap_or_else(|| format!("step {}", sid));
        let field = if parts[2] == "output" && parts.len() >= 4 { parts[parts.len() - 1] } else { parts[2] };
        let label = field_label(field).map(|l| l.to_string()).unwrap_or_else(|| field.to_string());
        return format!("{} › {}", name, label);
    }
    if parts[0] == "trigger" {
        return format!("the trigger's {}", parts[parts.len() - 1]);
    }
    "a value".to_string()
}

/// A step's own name, or a name from its kind.
pub fn step_label(s: &DataObject) -> String {
    let n = s.try_get_string("name").unwrap_or_default();
    if !n.trim().is_empty() { n.trim().to_string() } else { format!("step {}", s.try_get_string("id").unwrap_or_default()) }
}

/// The names the editor gives new steps ("Check a website", "Only if"):
/// they say nothing about this step, so the sentence uses what it does.
pub fn generic_name(n: &str) -> bool {
    const GENERIC: [&str; 15] = ["Post to a chat", "Zip a folder", "List a folder", "Check disk space", "Is a machine online?",
        "Run a script", "Check a website", "Call a web address", "Use a connected app", "Only continue if…",
        "Run a command", "Call a URL", "Use a tool", "Only if", "Condition"];
    GENERIC.contains(&n.trim())
}

/// What a step does, in words: its own name, or (no name, or a generic one)
/// a phrase from its kind. `peer_name` turns a peer id into a name.
pub fn step_phrase(s: &DataObject, steps: &DataArray, peer_name: &dyn Fn(&str) -> String) -> String {
    let n = s.try_get_string("name").unwrap_or_default();
    if !n.trim().is_empty() && !generic_name(&n) {
        return n.trim().to_string();
    }
    let p = s.try_get_object("params").unwrap_or_else(|_| DataObject::new());
    let peer = s.try_get_string("peer").unwrap_or_default();
    let on = if peer.is_empty() { String::new() } else { format!(" on {}", peer_name(&peer)) };
    match s.try_get_string("kind").unwrap_or_default().as_str() {
        "script" => format!("run a script{}", on),
        "http" => {
            let url = p.try_get_string("url").unwrap_or_default();
            if url.is_empty() || has_template(&host_of(&url)) { format!("call a web address{}", on) }
            else { format!("call {}{}", host_of(&url), on) }
        }
        "mcp" => {
            let tool = p.try_get_string("tool").unwrap_or_default();
            if tool.is_empty() { "use a tool".to_string() } else { format!("use the tool {}", tool) }
        }
        "condition" => {
            let w = s.try_get_string("when").unwrap_or_default();
            format!("stop unless {}", plain_value(&w, steps))
        }
        "command" => {
            let lib = p.try_get_string("lib").unwrap_or_default();
            let ctl = p.try_get_string("ctl").unwrap_or_default();
            let cmd = p.try_get_string("cmd").unwrap_or_default();
            let a = p.try_get_object("params").unwrap_or_else(|_| DataObject::new());
            let arg = |k: &str| a.try_get_string(k).unwrap_or_default();
            match (lib.as_str(), ctl.as_str(), cmd.as_str()) {
                ("automations", "actions", "zip") | ("app", "util", "zip") => {
                    let src = arg("srcdir");
                    if src.is_empty() || has_template(&src) { format!("zip a folder{}", on) } else { format!("zip {}{}", last_segment(&src), on) }
                }
                ("automations", "actions", "browse") => {
                    let path = arg("path");
                    if path.is_empty() || has_template(&path) { format!("list a folder{}", on) } else { format!("list {}{}", last_segment(&path), on) }
                }
                ("automations", "actions", "disks") => format!("check the disks{}", on),
                ("automations", "actions", "check_site") => {
                    let url = arg("url");
                    if url.is_empty() || has_template(&url) { format!("open a website{}", on) } else { format!("open {}{}", host_of(&url), on) }
                }
                ("automations", "actions", "peer_online") => {
                    let pr = arg("peer");
                    if pr.is_empty() || has_template(&pr) { "check a machine".to_string() } else { format!("check {}", peer_name(&pr)) }
                }
                (_, _, c) if !c.is_empty() => format!("run {}{}", c.replace('_', " "), on),
                _ => format!("run a command{}", on),
            }
        }
        _ => "do something".to_string(),
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match (c.next(), c.clone().next()) {
        // Keep "URL", "Pi" style words: lower only a capital followed by a lowercase letter.
        (Some(f), Some(n)) if f.is_uppercase() && n.is_lowercase() => f.to_lowercase().collect::<String>() + c.as_str(),
        (Some(f), _) => f.to_string() + c.as_str(),
        (None, _) => String::new(),
    }
}

fn part(kind: &str, text: &str, step: Option<&str>) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("kind", kind);
    o.put_string("text", text);
    if let Some(s) = step { o.put_string("step", s); }
    o
}

/// The sentence and its parts. `peer_name` names a peer; `failure_phrase`
/// names what an on_failure automation does (None when it can't be read).
pub fn describe_with(rec: &DataObject, peer_name: &dyn Fn(&str) -> String,
                     failure_phrase: &dyn Fn(&str) -> Option<String>) -> (String, DataArray) {
    let mut parts = DataArray::new();
    let t = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
    let tp = trigger_phrase(&t);
    parts.push_object(part("trigger", &tp, None));
    let steps = rec.try_get_array("steps").unwrap_or_else(|_| DataArray::new());
    if steps.len() == 0 {
        parts.push_object(part("text", ": nothing to do yet.", None));
    } else {
        for (i, s) in steps.objects().iter().enumerate() {
            if i == SENTENCE_STEPS {
                let more = steps.len() - SENTENCE_STEPS;
                parts.push_object(part("text", &format!(", … and {} more step{}", more, if more == 1 { "" } else { "s" }), None));
                break;
            }
            let s = s.object();
            parts.push_object(part("text", if i == 0 { ", " } else { ", then " }, None));
            let phrase = lower_first(&step_phrase(&s, &steps, peer_name));
            parts.push_object(part("step", &phrase, Some(&s.try_get_string("id").unwrap_or_default())));
        }
        if let Ok(f) = rec.try_get_string("on_failure") {
            if !f.is_empty() {
                let what = failure_phrase(&f).unwrap_or_else(|| "start another automation".to_string());
                parts.push_object(part("text", &format!(", and if it fails, {}", lower_first(&what)), None));
            }
        }
        parts.push_object(part("text", ".", None));
    }
    let sentence: String = parts.objects().iter().map(|p| p.object().get_string("text")).collect();
    (sentence, parts)
}

/// The instance's names: peers from the engine, on_failure from its record.
pub fn describe_record(rec: &DataObject) -> (String, DataArray) {
    let peer_name = |p: &str| -> String {
        crate::automations::engine::run::peer_status(p).map(|(n, _)| n).filter(|n| !n.is_empty()).unwrap_or_else(|| "another machine".to_string())
    };
    let failure = |id: &str| -> Option<String> {
        if !valid_id(id) { return None; }
        let r = load_automation(id).ok()?;
        let steps = r.try_get_array("steps").ok()?;
        if steps.len() == 1 {
            let s = steps.get_object(0);
            Some(step_phrase(&s, &steps, &|_: &str| "another machine".to_string()))
        } else {
            Some(format!("start {}", r.try_get_string("name").unwrap_or_else(|_| "another automation".to_string())))
        }
    };
    describe_with(rec, &peer_name, &failure)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    fn say(json: &str) -> String {
        init();
        let r = DataObject::from_string(json);
        describe_with(&r, &|p: &str| format!("peer-{}", p), &|_: &str| Some("Post to Team chat".to_string())).0
    }
    #[test]
    fn triggers_read_as_words() {
        assert_eq!(say(r#"{"trigger":{"kind":"schedule","every":{"n":1,"unit":"days"},"at":"02:00"},"steps":[{"id":"s1","name":"Zip Documents","kind":"command"}]}"#),
                   "Every day at 2:00, zip Documents.");
        assert_eq!(say(r#"{"trigger":{"kind":"schedule","every":{"n":15,"unit":"minutes"}},"steps":[]}"#), "Every 15 minutes: nothing to do yet.");
        assert_eq!(say(r#"{"trigger":{"kind":"schedule","cron":"0 9 * * 1"},"steps":[]}"#), "On the schedule 0 9 * * 1: nothing to do yet.");
        assert_eq!(say(r#"{"trigger":{"kind":"manual"},"steps":[]}"#), "When you press Run: nothing to do yet.");
        assert_eq!(say(r#"{"trigger":{"kind":"event","app":"camera","event":"motion_begin"},"steps":[]}"#), "When Camera says motion_begin: nothing to do yet.");
        assert_eq!(say(r#"{"trigger":{"kind":"webhook"},"steps":[]}"#), "When another program calls its web address: nothing to do yet.");
    }
    #[test]
    fn steps_without_names_read_by_kind() {
        let s = say(r#"{"trigger":{"kind":"manual"},"steps":[
            {"id":"s1","kind":"script","peer":"abc","params":{}},
            {"id":"s2","kind":"http","params":{"url":"https://hooks.example.com/x"}},
            {"id":"s3","kind":"command","params":{"lib":"automations","ctl":"actions","cmd":"check_site","params":{"url":"https://example.com/"}}}]}"#);
        assert_eq!(s, "When you press Run, run a script on peer-abc, then call hooks.example.com, then open example.com.");
    }
    #[test]
    fn conditions_use_plain_names() {
        let s = say(r#"{"trigger":{"kind":"manual"},"steps":[
            {"id":"s1","name":"Open my website","kind":"command","params":{}},
            {"id":"s2","kind":"condition","when":"{{steps.s1.output.down}}"}]}"#);
        assert_eq!(s, "When you press Run, open my website, then stop unless Open my website › Is down.");
    }
    #[test]
    fn long_ones_are_cut_and_failure_is_named() {
        let s = say(r#"{"trigger":{"kind":"manual"},"on_failure":"k1","steps":[
            {"id":"s1","name":"Alpha","kind":"script"},{"id":"s2","name":"Beta","kind":"script"},
            {"id":"s3","name":"Gamma","kind":"script"},{"id":"s4","name":"D","kind":"script"},{"id":"s5","name":"E","kind":"script"}]}"#);
        assert_eq!(s, "When you press Run, alpha, then beta, then gamma, … and 2 more steps, and if it fails, post to Team chat.");
    }
    #[test]
    fn generic_names_read_as_what_the_step_does() {
        let s = say(r#"{"trigger":{"kind":"manual"},"steps":[
            {"id":"s1","name":"Check a website","kind":"command","params":{"lib":"automations","ctl":"actions","cmd":"check_site","params":{"url":"https://example.com"}}},
            {"id":"s2","name":"Only continue if…","kind":"condition","when":"{{steps.s1.output.down}}"}]}"#);
        assert_eq!(s, "When you press Run, open example.com, then stop unless Check a website › Is down.");
    }
    #[test]
    fn names_stay_text_and_capitals_stay() {
        let s = say(r#"{"trigger":{"kind":"manual"},"steps":[{"id":"s1","name":"<b>URL</b> check","kind":"script"}]}"#);
        assert_eq!(s, "When you press Run, <b>URL</b> check.");
        let s = say(r#"{"trigger":{"kind":"manual"},"steps":[{"id":"s1","name":"URL check","kind":"script"}]}"#);
        assert_eq!(s, "When you press Run, URL check.");
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["automation"], || {
        let arg_0: Data = o.get_property("automation");
        describe(arg_0)
    })
}

pub fn describe(automation: Data) -> DataObject {
let rec = match &automation {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(x) if !x.trim().is_empty() => match DataObject::try_from_string(x) {
        Ok(o) => o,
        Err(_) => return reply_err("The automation must be a JSON object."),
    },
    _ => return reply_err("The automation must be a JSON object."),
};
let (sentence, parts) = describe_record(&rec);
let mut o = DataObject::new();
o.put_string("sentence", &sentence);
o.put_array("parts", parts);
reply_obj(o)

}
