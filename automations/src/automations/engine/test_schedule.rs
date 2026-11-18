use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::engine::arm::*;

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        test_schedule()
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
