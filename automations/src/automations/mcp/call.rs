use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::mcp::client::*;
use serde_json::Value;

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["server", "tool", "args", "fingerprint", "timeout_secs"], || {
        let arg_0: String = o.get_string("server");
        let arg_1: String = o.get_string("tool");
        let arg_2: Data = o.get_property("args");
        let arg_3: Data = o.get_property("fingerprint");
        let arg_4: Data = o.get_property("timeout_secs");
        call(arg_0, arg_1, arg_2, arg_3, arg_4)
    })
}

pub fn call(server: String, tool: String, args: Data, fingerprint: Data, timeout_secs: Data) -> DataObject {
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

}
