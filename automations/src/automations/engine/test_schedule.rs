use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &[], || {
        test_schedule()
    })
}

pub fn test_schedule() -> DataObject {
// Exercises the schedule functions in UTC (no daylight saving there; the
// DST cases are in the crate's unit tests with a test zone).
let mut checks = DataArray::new();
let utc = chrono::Utc;
let ms = |y: i32, mo: u32, d: u32, h: u32, mi: u32| -> i64 {
    chrono::NaiveDate::from_ymd_opt(y, mo, d).unwrap().and_hms_opt(h, mi, 0).unwrap().and_utc().timestamp_millis()
};
let next = |t: &str, anchor: i64, now: i64| next_fire(&DataObject::from_string(t), anchor, now, &utc);
match next(r#"{"every":{"n":1,"unit":"days"},"at":"02:30"}"#, ms(2026, 5, 1, 12, 0), ms(2026, 5, 3, 3, 0)) {
    Ok(Some(t)) => check_item(&mut checks, "every day at 02:30", t == ms(2026, 5, 4, 2, 30), &t.to_string()),
    other => check_item(&mut checks, "every day at 02:30", false, &format!("{:?}", other)),
}
match next(r#"{"every":{"n":2,"unit":"weeks"},"at":"09:00"}"#, ms(2026, 4, 6, 15, 0), ms(2026, 4, 6, 15, 0)) {
    Ok(Some(t)) => check_item(&mut checks, "every 2 weeks at 09:00", t == ms(2026, 4, 20, 9, 0), &t.to_string()),
    other => check_item(&mut checks, "every 2 weeks at 09:00", false, &format!("{:?}", other)),
}
match next(r#"{"cron":"0 12 31 * *"}"#, 0, ms(2026, 4, 1, 0, 0)) {
    Ok(Some(t)) => check_item(&mut checks, "cron on the 31st skips short months", t == ms(2026, 5, 31, 12, 0), &t.to_string()),
    other => check_item(&mut checks, "cron on the 31st skips short months", false, &format!("{:?}", other)),
}
check_item(&mut checks, "bad cron lines are refused", ["* * *", "60 * * * *", "*/0 * * * *"].iter().all(|c| check_cron(c).is_err()), "");
let d = DataObject::from_string(r#"{"camera":"front","level":3}"#);
check_item(&mut checks, "event match", data_matches(&DataObject::from_string(r#"{"camera":"front"}"#), &d) && !data_matches(&DataObject::from_string(r#"{"level":"3"}"#), &d), "");
checks_reply(checks)

}
