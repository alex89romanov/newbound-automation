// Newest first. automation empty/null = every automation; status filters;
// before (ms) pages: only runs that started earlier.
let aid = match &automation { Data::DString(s) => s.clone(), _ => String::new() };
let want = match &status { Data::DString(s) => s.clone(), _ => String::new() };
let limit = opt_int(&limit).unwrap_or(50).clamp(1, 500) as usize;
let before = opt_int(&before);
let owners = if aid.is_empty() {
    run_owners()
} else {
    if !valid_id(&aid) {
        return reply_err(&format!("'{}' is not a valid automation id.", aid));
    }
    vec![aid.clone()]
};
let mut all: Vec<DataObject> = Vec::new();
for a in owners {
    for r in runs_of(&a) {
        let st = r.try_get_string("status").unwrap_or_default();
        if !want.is_empty() && st != want {
            continue;
        }
        if let Some(b) = before {
            if r.try_get_int("started").unwrap_or(0) >= b {
                continue;
            }
        }
        all.push(r);
    }
}
all.sort_by(|a, b| b.try_get_int("started").unwrap_or(0).cmp(&a.try_get_int("started").unwrap_or(0)));
let more = all.len() > limit;
let viewer = session_user(&nn_sessionid);
let mut rows = DataArray::new();
let mut last = None;
for r in all.iter().take(limit) {
    let mut row = run_summary(r);
    add_who(&mut row, &viewer);
    rows.push_object(row);
    last = r.try_get_int("started").ok();
}
let mut o = reply_list(rows);
match (more, last) {
    (true, Some(t)) => o.put_int("next_before", t),
    _ => o.put_null("next_before"),
}
o
