let warn = match &warn_percent {
    Data::DNull => 90.0,
    d => match number_param(d) {
        Some(x) if x > 0.0 && x <= 100.0 => x,
        _ => return reply_err("The warning level must be a percentage between 1 and 100."),
    },
};
let list = match disk_list() {
    Ok(l) => l,
    Err(e) => return reply_err(&e),
};
if list.is_empty() {
    return reply_err("This machine didn't report any disks.");
}
flat_ok(disks_reply(&list, warn))
