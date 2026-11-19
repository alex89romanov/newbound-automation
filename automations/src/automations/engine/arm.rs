use ndata::dataobject::DataObject;
use ndata::data::Data;
use flowlang::datastore::DataStore;
use chrono::{DateTime, Datelike, Duration as CDuration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc};
use crate::automations::engine::files::*;
use crate::automations::engine::run::start_run;

// Triggers (00-COMMON 4.3, 4.7; 1-FOUNDATION F7, F8). Schedules arm one
// in-memory flowlang timer for the next fire only and re-arm after each
// fire, so DST and clock changes are recomputed every time. Events use a
// fixed pool of listener slots (see "Events" below). Nothing is written to
// the store.

// ---------------------------------------------------------------- cron

/// A parsed 5-field cron line: minute hour day-of-month month day-of-week.
#[derive(Debug, Clone, PartialEq)]
pub struct Cron {
    pub minutes: Vec<bool>,  // 0-59
    pub hours: Vec<bool>,    // 0-23
    pub dom: Vec<bool>,      // 1-31 (index 0 unused)
    pub months: Vec<bool>,   // 1-12 (index 0 unused)
    pub dow: Vec<bool>,      // 0-6, Sunday = 0
    pub dom_any: bool,
    pub dow_any: bool,
}

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

fn field(spec: &str, min: u32, max: u32, names: &[&str], what: &str) -> Result<(Vec<bool>, bool), String> {
    let mut set = vec![false; (max + 1) as usize];
    let any = spec == "*" || spec == "?";
    let value = |s: &str| -> Result<u32, String> {
        let l = s.to_ascii_lowercase();
        if let Some(i) = names.iter().position(|n| *n == l) {
            return Ok(i as u32 + if names.len() == 12 { 1 } else { 0 });
        }
        s.parse::<u32>().map_err(|_| format!("'{}' is not a valid {}.", s, what))
    };
    for part in spec.split(',') {
        if part.is_empty() {
            return Err(format!("The {} field has an empty item.", what));
        }
        let (range, step) = match part.split_once('/') {
            Some((r, s)) => {
                let st: u32 = s.parse().map_err(|_| format!("'{}' is not a valid step in the {} field.", s, what))?;
                if st == 0 {
                    return Err(format!("A step of 0 in the {} field never moves.", what));
                }
                (r, st)
            }
            None => (part, 1),
        };
        let (lo, hi) = if range == "*" || range == "?" {
            (min, max)
        } else if let Some((a, b)) = range.split_once('-') {
            (value(a)?, value(b)?)
        } else {
            let v = value(range)?;
            (v, if part.contains('/') { max } else { v })
        };
        if lo < min || hi > max || lo > hi {
            return Err(format!("{}-{} is outside the {} field ({}-{}).", lo, hi, what, min, max));
        }
        let mut v = lo;
        while v <= hi {
            set[v as usize] = true;
            v += step;
        }
    }
    Ok((set, any))
}

impl Cron {
    pub fn parse(line: &str) -> Result<Cron, String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 5 {
            return Err(format!("A cron line has 5 fields (minute hour day month weekday); this one has {}.", parts.len()));
        }
        let (minutes, _) = field(parts[0], 0, 59, &[], "minute")?;
        let (hours, _) = field(parts[1], 0, 23, &[], "hour")?;
        let (dom, dom_any) = field(parts[2], 1, 31, &[], "day of the month")?;
        let (months, _) = field(parts[3], 1, 12, &MONTHS, "month")?;
        let (mut dow7, dow_any) = field(parts[4], 0, 7, &DAYS, "day of the week")?;
        if dow7[7] {
            dow7[0] = true;
        }
        dow7.truncate(7);
        Ok(Cron { minutes, hours, dom, months, dow: dow7, dom_any, dow_any })
    }

    /// Whether a local wall-clock minute matches. When both day fields are
    /// restricted, either one matching is enough (classic cron).
    pub fn matches(&self, t: &NaiveDateTime) -> bool {
        if !self.minutes[t.minute() as usize] || !self.hours[t.hour() as usize] || !self.months[t.month() as usize] {
            return false;
        }
        let d = self.dom[t.day() as usize];
        let w = self.dow[t.weekday().num_days_from_sunday() as usize];
        match (self.dom_any, self.dow_any) {
            (true, true) => true,
            (false, true) => d,
            (true, false) => w,
            (false, false) => d || w,
        }
    }
}

// ---------------------------------------------------------------- next fire

fn unit_ms(unit: &str) -> Option<i64> {
    match unit {
        "seconds" => Some(1000),
        "minutes" => Some(60_000),
        "hours" => Some(3_600_000),
        _ => None,
    }
}

/// A local wall-clock time as UTC milliseconds. In a DST gap the time
/// moves forward an hour; when it occurs twice, the first one counts.
pub fn local_to_ms<Tz: TimeZone>(tz: &Tz, t: &NaiveDateTime) -> i64 {
    match tz.from_local_datetime(t).earliest() {
        Some(d) => d.timestamp_millis(),
        None => match tz.from_local_datetime(&(*t + CDuration::hours(1))).earliest() {
            Some(d) => d.timestamp_millis(),
            None => Utc.from_utc_datetime(t).timestamp_millis(),
        },
    }
}

fn local_of<Tz: TimeZone>(tz: &Tz, ms: i64) -> NaiveDateTime {
    let utc = DateTime::<Utc>::from_timestamp_millis(ms).unwrap_or_default();
    tz.from_utc_datetime(&utc.naive_utc()).naive_local()
}

/// When a schedule trigger fires next, strictly after `now` (UTC ms).
/// `anchor` (UTC ms, the automation's last save) is where "every N"
/// counts from, so fires don't drift and a restart doesn't move them.
/// Days and weeks keep the local wall-clock time across DST changes.
/// None: a cron line that never matches within a year.
pub fn next_fire<Tz: TimeZone>(trigger: &DataObject, anchor: i64, now: i64, tz: &Tz) -> Result<Option<i64>, String> {
    if let Ok(line) = trigger.try_get_string("cron") {
        if !line.trim().is_empty() {
            let cron = Cron::parse(line.trim())?;
            // From the next whole minute, minute by minute in UTC, matched
            // in local time: a local time skipped by DST never fires, one
            // that occurs twice fires twice.
            let mut t = (now / 60_000 + 1) * 60_000;
            let end = t + 366 * 24 * 60 * 60_000;
            while t < end {
                if cron.matches(&local_of(tz, t)) {
                    return Ok(Some(t));
                }
                t += 60_000;
            }
            return Ok(None);
        }
    }
    let every = trigger.try_get_object("every").map_err(|_| "A schedule needs every {n, unit} or a cron line.".to_string())?;
    let n = every.try_get_int("n").unwrap_or(1).max(1);
    let unit = every.try_get_string("unit").unwrap_or_default();
    if let Some(u) = unit_ms(&unit) {
        let step = n * u;
        let k = if now < anchor { 0 } else { (now - anchor) / step + 1 };
        return Ok(Some(anchor + k * step));
    }
    let days = match unit.as_str() {
        "days" => n,
        "weeks" => 7 * n,
        _ => return Err(format!("'{}' is not a schedule unit.", unit)),
    };
    let anchor_local = local_of(tz, anchor);
    let time = match trigger.try_get_string("at") {
        Ok(at) if !at.is_empty() => {
            let (h, m) = crate::automations::engine::check::parse_hhmm(&at)
                .ok_or_else(|| format!("The time of day '{}' must be HH:MM.", at))?;
            NaiveTime::from_hms_opt(h, m, 0).unwrap()
        }
        _ => anchor_local.time(),
    };
    let start: NaiveDate = anchor_local.date();
    let now_local = local_of(tz, now).date();
    let mut k = ((now_local - start).num_days() / days - 1).max(0);
    loop {
        let date = start + CDuration::days(k * days);
        let t = local_to_ms(tz, &date.and_time(time));
        if t > now && t > anchor {
            return Ok(Some(t));
        }
        k += 1;
    }
}

/// Cron syntax check for validation.
pub fn check_cron(line: &str) -> Result<(), String> {
    Cron::parse(line).map(|_| ())
}

// ---------------------------------------------------------------- arming

fn timer_id(aid: &str) -> String {
    format!("automations-schedule-{}", aid)
}

/// The command record id of automations.<ctl>.<cmd>.
pub fn command_record(ctl: &str, cmd: &str) -> Option<String> {
    use crate::automations::automations::catalog::{commands_of, controls_of};
    let store = DataStore::new();
    let ctl_id = controls_of(&store, "automations").into_iter().find(|(n, _)| n == ctl)?.1;
    commands_of(&store, "automations", &ctl_id).into_iter().find(|(n, _)| n == cmd).map(|(_, id)| id)
}

/// Arms the next fire of a schedule: one flowlang timer calling
/// engine.on_timer {automation, at}. Returns the fire time.
pub fn arm_schedule(rec: &DataObject) -> Result<Option<i64>, String> {
    let aid = rec.try_get_string("id").unwrap_or_default();
    let trigger = rec.try_get_object("trigger").unwrap_or_else(|_| DataObject::new());
    let anchor = rec.try_get_int("updated").unwrap_or_else(|_| now_ms());
    let next = next_fire(&trigger, anchor, now_ms(), &chrono::Local)?;
    let tid = timer_id(&aid);
    flowlang::appserver::remove_timer(&tid);
    let mut sched = engine_state("schedule");
    sched.remove_property(&aid);
    let Some(at) = next else { return Ok(None) };
    let cmd = command_record("engine", "on_timer").ok_or("engine.on_timer is missing from the store.")?;
    let mut params = DataObject::new();
    params.put_string("automation", &aid);
    params.put_int("at", at);
    let mut t = DataObject::new();
    t.put_string("cmd", &cmd);
    t.put_string("cmddb", "automations");
    t.put_object("params", params);
    t.put_int("start", (at - now_ms()).max(0));
    t.put_string("startunit", "milliseconds");
    t.put_int("interval", 0);
    t.put_string("intervalunit", "milliseconds");
    t.put_boolean("repeat", false);
    t.put_string("name", &format!("automation {}", aid));
    t.put_string("ctlname", "engine");
    flowlang::appserver::add_timer(&tid, t);
    sched.put_int(&aid, at);
    Ok(Some(at))
}

/// When an automation fires next (schedules that are armed), or None.
pub fn next_run_of(aid: &str) -> Option<i64> {
    engine_state("schedule").try_get_int(aid).ok()
}

/// Disarms everything an automation had armed.
pub fn disarm_automation(aid: &str) {
    flowlang::appserver::remove_timer(&timer_id(aid));
    engine_state("schedule").remove_property(aid);
    engine_state("arm_errors").remove_property(aid);
    if let Err(e) = rearm_events() {
        eprintln!("automations: {}", e);
    }
}

/// Arms an automation's trigger from its record (disarming first). A
/// disabled automation is only disarmed. Errors are kept for the list.
pub fn arm_automation(rec: &DataObject) -> Result<(), String> {
    let aid = rec.try_get_string("id").unwrap_or_default();
    flowlang::appserver::remove_timer(&timer_id(&aid));
    engine_state("schedule").remove_property(&aid);
    let mut errors = engine_state("arm_errors");
    errors.remove_property(&aid);
    let mut result = Ok(());
    if rec.try_get_boolean("enabled").unwrap_or(false) {
        let kind = rec.try_get_object("trigger").ok().and_then(|t| t.try_get_string("kind").ok()).unwrap_or_default();
        if kind == "schedule" {
            match arm_schedule(rec) {
                Ok(Some(_)) => {}
                Ok(None) => result = Err("This schedule never fires (its cron line matches no time within a year).".to_string()),
                Err(e) => result = Err(e),
            }
        }
    }
    if let Err(e) = rearm_events() {
        if result.is_ok() { result = Err(e); }
    }
    if let Err(e) = &result {
        errors.put_string(&aid, e);
    }
    result
}

/// The arming problem of an automation, if any (shown in the list).
pub fn arm_error(aid: &str) -> Option<String> {
    engine_state("arm_errors").try_get_string(aid).ok()
}

// ---------------------------------------------------------------- events
//
// A flowlang event listener calls a command with the event's data only,
// not the app or event name, and the generated wrapper of a Rust command
// passes only declared params. So each watched (app, event) pair gets one
// of SLOTS listener commands (engine.event_slot_<n>, in the store), and
// that command's entry in the platform's RUST_COMMANDS registry is pointed
// at a handler here that receives the whole data object and knows its
// slot. The slot table is in the globals, so it survives a hot reload; the
// registry entries are re-pointed every time events are armed.

pub const SLOTS: usize = 16;

macro_rules! slot_handlers {
    ($($n:literal => $f:ident),*) => {
        $(fn $f(data: DataObject) -> DataObject { slot_fired($n, data) })*
        fn slot_handler(n: usize) -> flowlang::rustcmd::Transform {
            match n { $($n => $f,)* _ => slot_0 }
        }
    };
}
slot_handlers!(0 => slot_0, 1 => slot_1, 2 => slot_2, 3 => slot_3, 4 => slot_4, 5 => slot_5, 6 => slot_6, 7 => slot_7,
               8 => slot_8, 9 => slot_9, 10 => slot_10, 11 => slot_11, 12 => slot_12, 13 => slot_13, 14 => slot_14, 15 => slot_15);

fn slot_fired(n: usize, data: DataObject) -> DataObject {
    let slots = engine_state("slots");
    let mut o = DataObject::new();
    match slots.try_get_object(&n.to_string()) {
        Ok(s) => {
            let app = s.try_get_string("app").unwrap_or_default();
            let ev = s.try_get_string("event").unwrap_or_default();
            let started = dispatch_event(&app, &ev, &data);
            o.put_string("status", "ok");
            o.put_int("started", started.len() as i64);
        }
        Err(_) => o.put_string("status", "ok"),
    }
    let mut a = DataObject::new();
    a.put_object("a", o);
    a
}

fn listener_id(n: usize) -> String {
    format!("automations-event-slot-{}", n)
}

/// Points slot n's command at its handler in the platform's registry.
fn point_slot(n: usize) -> Result<String, String> {
    let cmd = command_record("engine", &format!("event_slot_{}", n))
        .ok_or_else(|| format!("engine.event_slot_{} is missing from the store.", n))?;
    let store = DataStore::new();
    let impl_id = store.get_data("automations", &cmd).get_object("data").try_get_string("rust")
        .map_err(|_| format!("engine.event_slot_{} is not a Rust command.", n))?;
    let mut registry = DataStore::globals().get_object("RUST_COMMANDS");
    registry.put_object(&impl_id, flowlang::rustcmd::RustCmd::detail(impl_id.clone(), slot_handler(n), String::new()));
    Ok(cmd)
}

/// Re-computes which (app, event) pairs enabled automations watch, frees
/// the slots no one needs, and gives each new pair a free slot.
pub fn rearm_events() -> Result<(), String> {
    let _g = state_lock();
    let mut wanted: Vec<(String, String)> = Vec::new();
    for a in all_automations() {
        if !a.try_get_boolean("enabled").unwrap_or(false) {
            continue;
        }
        if let Ok(t) = a.try_get_object("trigger") {
            if t.try_get_string("kind").unwrap_or_default() == "event" {
                let pair = (t.try_get_string("app").unwrap_or_default(), t.try_get_string("event").unwrap_or_default());
                if !pair.0.is_empty() && !pair.1.is_empty() && !wanted.contains(&pair) {
                    wanted.push(pair);
                }
            }
        }
    }
    let mut slots = engine_state("slots");
    let mut have: Vec<(String, String)> = Vec::new();
    for n in 0..SLOTS {
        if let Ok(s) = slots.try_get_object(&n.to_string()) {
            let pair = (s.try_get_string("app").unwrap_or_default(), s.try_get_string("event").unwrap_or_default());
            if wanted.contains(&pair) {
                have.push(pair);
                point_slot(n)?;
            } else {
                flowlang::appserver::remove_event_listener(&listener_id(n));
                slots.remove_property(&n.to_string());
            }
        }
    }
    let mut full = Vec::new();
    for pair in wanted.into_iter().filter(|p| !have.contains(p)) {
        match (0..SLOTS).find(|n| !slots.has(&n.to_string())) {
            Some(n) => {
                let cmd = point_slot(n)?;
                let mut s = DataObject::new();
                s.put_string("app", &pair.0);
                s.put_string("event", &pair.1);
                slots.put_object(&n.to_string(), s);
                flowlang::appserver::add_event_listener(&listener_id(n), &pair.0, &pair.1, "automations", &cmd);
            }
            None => full.push(format!("{}/{}", pair.0, pair.1)),
        }
    }
    if full.is_empty() {
        Ok(())
    } else {
        Err(format!("At most {} different app events can be watched at once; not watching {}.", SLOTS, full.join(", ")))
    }
}

/// Whether every key of `want` equals the event data's value.
pub fn data_matches(want: &DataObject, data: &DataObject) -> bool {
    for (k, v) in want.objects() {
        if !data.has(&k) {
            return false;
        }
        let have = data.get_property(&k);
        let same = match (&v, &have) {
            (Data::DObject(_), Data::DObject(_)) => v.object().to_string() == have.object().to_string(),
            (Data::DArray(_), Data::DArray(_)) => v.array().to_string() == have.array().to_string(),
            (Data::DInt(a), Data::DFloat(b)) | (Data::DFloat(b), Data::DInt(a)) => (*a as f64) == *b,
            _ => Data::as_string(v.clone()) == Data::as_string(have.clone()) && std::mem::discriminant(&v) == std::mem::discriminant(&have),
        };
        if !same {
            return false;
        }
    }
    true
}

/// Starts every enabled event automation watching (app, event) whose
/// `match` fits the data. Returns the run ids.
pub fn dispatch_event(app: &str, event: &str, data: &DataObject) -> Vec<String> {
    let mut started = Vec::new();
    for a in all_automations() {
        if !a.try_get_boolean("enabled").unwrap_or(false) {
            continue;
        }
        let t = match a.try_get_object("trigger") { Ok(t) => t, Err(_) => continue };
        if t.try_get_string("kind").unwrap_or_default() != "event"
            || t.try_get_string("app").unwrap_or_default() != app
            || t.try_get_string("event").unwrap_or_default() != event {
            continue;
        }
        if let Ok(m) = t.try_get_object("match") {
            if !data_matches(&m, data) {
                continue;
            }
        }
        let mut trig = DataObject::new();
        trig.put_string("kind", "event");
        trig.put_string("app", app);
        trig.put_string("event", event);
        trig.put_object("data", data.deep_copy());
        let aid = a.try_get_string("id").unwrap_or_default();
        match start_run(&aid, trig, "event", None, 0) {
            Ok(r) => started.push(r.try_get_string("id").unwrap_or_default()),
            Err(e) => eprintln!("automations: event {}/{} could not start {}: {}", app, event, aid, e),
        }
    }
    started
}

// ---------------------------------------------------------------- boot

/// Library start: processes a stopped Newbound left running are stopped
/// (when provably a step's), runs left running or queued are marked failed,
/// then every enabled automation is armed.
pub fn boot() -> (i64, i64) {
    let leftovers = crate::automations::scripts::run::reap_leftovers();
    let stopped = leftovers.iter().filter(|l| l.outcome == "stopped").count();
    if !leftovers.is_empty() {
        eprintln!("automations: {} leftover script process group(s) found, {} stopped", leftovers.len(), stopped);
    }
    let mut orphans = 0;
    for aid in run_owners() {
        for mut r in runs_of(&aid) {
            let st = r.try_get_string("status").unwrap_or_default();
            if st == "running" || st == "queued" {
                let steps = r.get_array("steps");
                for i in 0..steps.len() {
                    let mut s = steps.get_object(i);
                    let ss = s.try_get_string("status").unwrap_or_default();
                    if ss == "running" {
                        let sid = s.try_get_string("id").unwrap_or_default();
                        let rid = r.try_get_string("id").unwrap_or_default();
                        let said = leftovers.iter().find(|l| l.run_id == rid && l.step_id == sid)
                            .map(|l| l.sentence())
                            .unwrap_or_else(|| "Newbound stopped during this step.".to_string());
                        s.put_string("status", "failed");
                        s.put_string("error", &said);
                    } else if ss == "pending" {
                        s.put_string("status", "skipped");
                        s.put_string("error", "Not run.");
                    }
                }
                r.put_string("status", "failed");
                r.put_string("error", "Newbound stopped during this run.");
                r.put_int("finished", now_ms());
                let _ = store_run(&r);
                orphans += 1;
            }
        }
    }
    let mut armed = 0;
    for a in all_automations() {
        if a.try_get_boolean("enabled").unwrap_or(false) {
            let aid = a.try_get_string("id").unwrap_or_default();
            match arm_automation(&a) {
                Ok(_) => armed += 1,
                Err(e) => eprintln!("automations: could not arm {}: {}", aid, e),
            }
        }
    }
    (orphans, armed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, MappedLocalTime};

    /// A US-Eastern-like zone with DST from 2026-03-08 07:00 UTC to
    /// 2026-11-01 06:00 UTC, so tests don't depend on this machine's zone.
    #[derive(Clone, Copy, Debug)]
    struct Zone;
    fn dst(utc: &NaiveDateTime) -> bool {
        let a = NaiveDate::from_ymd_opt(2026, 3, 8).unwrap().and_hms_opt(7, 0, 0).unwrap();
        let b = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap().and_hms_opt(6, 0, 0).unwrap();
        *utc >= a && *utc < b
    }
    impl TimeZone for Zone {
        type Offset = FixedOffset;
        fn from_offset(_: &FixedOffset) -> Self { Zone }
        fn offset_from_local_date(&self, _: &NaiveDate) -> MappedLocalTime<FixedOffset> { MappedLocalTime::None }
        fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
            let ok: Vec<FixedOffset> = [-4, -5].iter().filter_map(|h| {
                let off = FixedOffset::east_opt(h * 3600).unwrap();
                let utc = *local - CDuration::hours(*h as i64);
                if self.offset_from_utc_datetime(&utc) == off { Some(off) } else { None }
            }).collect();
            match ok.len() {
                0 => MappedLocalTime::None,
                1 => MappedLocalTime::Single(ok[0]),
                _ => MappedLocalTime::Ambiguous(ok[0], ok[1]),
            }
        }
        fn offset_from_utc_date(&self, _: &NaiveDate) -> FixedOffset { FixedOffset::east_opt(-5 * 3600).unwrap() }
        fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> FixedOffset {
            FixedOffset::east_opt(if dst(utc) { -4 } else { -5 } * 3600).unwrap()
        }
    }

    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
        local_to_ms(&Zone, &NaiveDate::from_ymd_opt(y, mo, d).unwrap().and_hms_opt(h, mi, 0).unwrap())
    }
    fn shown(ms: i64) -> String {
        local_of(&Zone, ms).format("%Y-%m-%d %H:%M").to_string()
    }
    fn next(t: &str, anchor: i64, now: i64) -> String {
        init();
        shown(next_fire(&DataObject::from_string(t), anchor, now, &Zone).unwrap().unwrap())
    }

    #[test]
    fn daily_at_keeps_the_wall_clock_across_dst() {
        let t = r#"{"kind":"schedule","every":{"n":1,"unit":"days"},"at":"09:00"}"#;
        let anchor = local(2026, 3, 1, 12, 0);
        assert_eq!(next(t, anchor, local(2026, 3, 7, 10, 0)), "2026-03-08 09:00");
        assert_eq!(next(t, anchor, local(2026, 3, 8, 10, 0)), "2026-03-09 09:00");
        assert_eq!(next(t, anchor, local(2026, 10, 31, 10, 0)), "2026-11-01 09:00");
        // Only 23 hours apart in UTC across the spring change.
        assert_eq!(local(2026, 3, 8, 9, 0) - local(2026, 3, 7, 9, 0), 23 * 3_600_000);
        // A time skipped by the spring change moves forward an hour.
        let gap = r#"{"kind":"schedule","every":{"n":1,"unit":"days"},"at":"02:30"}"#;
        assert_eq!(next(gap, anchor, local(2026, 3, 7, 12, 0)), "2026-03-08 03:30");
        assert_eq!(next(gap, anchor, local(2026, 3, 8, 12, 0)), "2026-03-09 02:30");
    }

    #[test]
    fn every_two_weeks_at_nine() {
        let t = r#"{"kind":"schedule","every":{"n":2,"unit":"weeks"},"at":"09:00"}"#;
        let anchor = local(2026, 4, 6, 15, 0); // a Monday, after 09:00
        assert_eq!(next(t, anchor, anchor), "2026-04-20 09:00");
        assert_eq!(next(t, anchor, local(2026, 4, 20, 9, 0)), "2026-05-04 09:00");
        assert_eq!(next(t, anchor, local(2026, 4, 25, 0, 0)), "2026-05-04 09:00");
        let early = local(2026, 4, 6, 8, 0);
        assert_eq!(next(t, early, early), "2026-04-06 09:00");
    }

    #[test]
    fn minutes_count_from_the_anchor_without_drift() {
        let t = r#"{"kind":"schedule","every":{"n":15,"unit":"minutes"}}"#;
        let anchor = local(2026, 5, 1, 10, 7);
        assert_eq!(next(t, anchor, anchor), "2026-05-01 10:22");
        assert_eq!(next(t, anchor, local(2026, 5, 1, 13, 0)), "2026-05-01 13:07");
    }

    #[test]
    fn cron_month_end_weekdays_and_dst() {
        let c = |line: &str, now: i64| next(&format!(r#"{{"kind":"schedule","cron":"{}"}}"#, line), 0, now);
        // The 31st skips months without one.
        assert_eq!(c("0 12 31 * *", local(2026, 4, 1, 0, 0)), "2026-05-31 12:00");
        assert_eq!(c("0 0 1 * *", local(2026, 1, 31, 23, 0)), "2026-02-01 00:00");
        assert_eq!(c("*/15 * * * *", local(2026, 5, 1, 10, 7)), "2026-05-01 10:15");
        assert_eq!(c("30 8 * * mon-fri", local(2026, 5, 1, 9, 0)), "2026-05-04 08:30"); // Fri -> Mon
        assert_eq!(c("0 9 * * 7", local(2026, 5, 1, 9, 0)), "2026-05-03 09:00"); // 7 = Sunday
        // 02:30 doesn't exist on the spring-change day.
        assert_eq!(c("30 2 * * *", local(2026, 3, 7, 12, 0)), "2026-03-09 02:30");
        for bad in ["* * *", "60 * * * *", "* 24 * * *", "*/0 * * * *", "x * * * *", "5-1 * * * *"] {
            assert!(Cron::parse(bad).is_err(), "{}", bad);
        }
        init();
        assert_eq!(next_fire(&DataObject::from_string(r#"{"cron":"0 0 30 2 *"}"#), 0, local(2026, 1, 1, 0, 0), &Zone).unwrap(), None);
    }

    #[test]
    fn event_match_compares_values_and_types() {
        init();
        let d = DataObject::from_string(r#"{"camera":"front","level":3,"on":true,"extra":"x"}"#);
        assert!(data_matches(&DataObject::from_string(r#"{"camera":"front"}"#), &d));
        assert!(data_matches(&DataObject::from_string(r#"{"level":3,"on":true}"#), &d));
        assert!(!data_matches(&DataObject::from_string(r#"{"camera":"back"}"#), &d));
        assert!(!data_matches(&DataObject::from_string(r#"{"level":"3"}"#), &d));
        assert!(!data_matches(&DataObject::from_string(r#"{"missing":1}"#), &d));
    }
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
        let arg_0: String = o.get_string("automation");
        arm(arg_0)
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

pub fn arm(automation: String) -> DataObject {
// Arms (or, when it is off, disarms) one automation's trigger.
let rec = match load_automation(&automation) {
    Ok(r) => r,
    Err(e) => return reply_err(&e),
};
let res = arm_automation(&rec);
let mut o = DataObject::new();
o.put_string("automation", &automation);
o.put_boolean("enabled", rec.try_get_boolean("enabled").unwrap_or(false));
match next_run_of(&automation) { Some(t) => o.put_int("next_run", t), None => o.put_null("next_run") }
match res {
    Ok(_) => reply_obj(o),
    Err(e) => reply_err(&e),
}

}
