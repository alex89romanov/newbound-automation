let def = match server_def(&server) {
    Ok(d) => d,
    Err(e) => return reply_err(&e),
};
let args_v = match json_param(&args) {
    Ok(v @ Value::Object(_)) | Ok(v @ Value::Null) => v,
    Ok(_) => return reply_err(&format!("The arguments of {} must be an object.", tool)),
    Err(_) => return reply_err(&format!("The arguments of {} aren't valid JSON.", tool)),
};
let fp = match &fingerprint {
    Data::DString(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
    _ => None,
};
let secs: u64 = match &timeout_secs {
    Data::DNull => DEFAULT_CALL_SECS,
    Data::DInt(i) if *i >= 1 && (*i as u64) <= MAX_CALL_SECS => *i as u64,
    Data::DFloat(f) if *f >= 1.0 && *f <= MAX_CALL_SECS as f64 => *f as u64,
    Data::DString(s) if s.trim().is_empty() => DEFAULT_CALL_SECS,
    Data::DString(s) => match s.trim().parse::<u64>() {
        Ok(n) if n >= 1 && n <= MAX_CALL_SECS => n,
        _ => return reply_err(&format!("timeout_secs must be a whole number from 1 to {}.", MAX_CALL_SECS)),
    },
    _ => return reply_err(&format!("timeout_secs must be a whole number from 1 to {}.", MAX_CALL_SECS)),
};
match crate::automations::mcp::client::call(&def, &tool, args_v, fp, std::time::Duration::from_secs(secs)) {
    Ok(m) => {
        let mut o = DataObject::new();
        for (k, v) in m.iter() {
            put_json(&mut o, k, v);
        }
        flat_ok(o)
    }
    Err(e) => mcp_reply_err(&e),
}
