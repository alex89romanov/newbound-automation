use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::vault::core as vault;
use rmcp::model::{CallToolRequestParams, CallToolResponse, ClientCapabilities, ClientConfig, Implementation, ProtocolVersion};
use serde_json::{self, json, Map, Value};
use rmcp::service::{NotificationContext, Peer, RoleClient, RunningService, ServiceError};
use rmcp::{ClientHandler, ServiceExt};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

// Newbound as an MCP client (3-VAULT-MCP M1-M5).
//
// Server definitions live in runtime/automations/mcp/servers.json. They hold
// vault NAMES (auth.secret, env values), never values; the values are
// resolved here, inside the instance, when a connection starts.
//
// The official Rust SDK (rmcp) does the protocol: the streamable-HTTP client
// transport and the child-process (stdio) transport. It is async (tokio), so
// this module owns one small multi-thread runtime, made on first use, and the
// synchronous commands wait on it from their own (non-runtime) thread.
//
// One connection per server, kept open. A stdio server is one child process,
// started on first use, restarted with backoff (1, 2, 4 ... 60 s) when it
// dies, stopped on remove/disable. Its stderr goes to mcp/<id>.log (1 MB,
// rotated once), with the server's secret values replaced by ••••(name).
//
// Everything a server sends (names, descriptions, instructions, results) is
// untrusted data. It is returned as data and never interpreted.

pub const CONNECT_SECS: u64 = 15;
pub const DEFAULT_CALL_SECS: u64 = 60;
pub const MAX_CALL_SECS: u64 = 600;
pub const TOOLS_CACHE_SECS: u64 = 300;
pub const LOG_LIMIT: u64 = 1024 * 1024;
pub const MAX_ARGS: usize = 100;
pub const PROTOCOL: &str = "2025-11-25";

pub const STDIO_WARNING: &str = "A stdio server runs a program on this computer with the same power as a script step: it can read and change anything this Newbound instance can. Add only programs you trust.";

// ---- small helpers ----

/// A FLAT success reply.
pub fn flat_ok(mut o: DataObject) -> DataObject {
    o.put_string("status", "ok");
    o
}

/// Puts any JSON value into an ndata object.
pub fn put_json(o: &mut DataObject, key: &str, v: &Value) {
    let mut m = Map::new();
    m.insert("v".to_string(), v.clone());
    let w = DataObject::from_json(Value::Object(m));
    o.set_property(key, w.get_property("v"));
}

/// An ndata value as JSON. Text that holds JSON is parsed, other text stays text.
pub fn json_of(d: &Data) -> Value {
    match d {
        Data::DNull => Value::Null,
        Data::DBoolean(b) => Value::Bool(*b),
        Data::DInt(i) => json!(i),
        Data::DFloat(f) => json!(f),
        Data::DString(s) => Value::String(s.clone()),
        Data::DObject(_) => d.object().to_json(),
        Data::DArray(_) => {
            let mut o = DataObject::new();
            o.set_property("v", d.clone());
            o.to_json().get("v").cloned().unwrap_or(Value::Null)
        }
        _ => Value::Null,
    }
}

/// A param that may be an object, JSON text, or null.
pub fn json_param(d: &Data) -> Result<Value, String> {
    match d {
        Data::DNull => Ok(Value::Null),
        Data::DString(s) if s.trim().is_empty() => Ok(Value::Null),
        Data::DString(s) => serde_json::from_str(s).map_err(|_| "This isn't valid JSON.".to_string()),
        _ => Ok(json_of(d)),
    }
}

fn s_of(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

/// JSON with object keys sorted and no whitespace.
pub fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", serde_json::to_string(k).unwrap_or_default(), canonical(&m[k.as_str()])))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{:02x}", b)).collect()
}

/// SHA-256 of the canonical JSON of {name, input_schema, output_schema}
/// (output_schema is null when the tool has none).
pub fn fingerprint(name: &str, input_schema: &Value, output_schema: &Value) -> String {
    let v = json!({"name": name, "input_schema": input_schema, "output_schema": output_schema});
    sha256_hex(canonical(&v).as_bytes())
}

/// Replaces every secret value (4 bytes or more) in text, and its base64
/// and URL-encoded forms, with ••••(name).
pub fn redact(text: &str, secrets: &[(String, String)]) -> String {
    use base64::Engine as _;
    let mut out = text.to_string();
    let mut list: Vec<(String, String)> = secrets.iter().filter(|(_, v)| v.len() >= 4).cloned().collect();
    list.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    for (name, value) in list {
        let b64 = base64::engine::general_purpose::STANDARD.encode(value.as_bytes());
        let mut forms = vec![value.clone(), b64.clone(), b64.trim_end_matches('=').to_string(), url_encode(&value)];
        forms.retain(|f| f.len() >= 4);
        forms.dedup();
        for f in forms {
            out = out.replace(&f, &format!("••••({})", name));
        }
    }
    out
}

fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{:02X}", b));
        }
    }
    o
}

// ---- server definitions ----

static DEFS_LOCK: Mutex<()> = Mutex::new(());

pub fn defs_lock() -> std::sync::MutexGuard<'static, ()> {
    DEFS_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn mcp_dir() -> Result<PathBuf, String> {
    sub_dir(&["mcp"])
}

pub fn load_servers() -> Result<DataObject, String> {
    let p = mcp_dir()?.join("servers.json");
    if !p.is_file() {
        return Ok(DataObject::new());
    }
    read_json(&p)
}

pub fn save_servers(o: &DataObject) -> Result<(), String> {
    let p = mcp_dir()?.join("servers.json");
    vault::write_private(&p, o.to_string().as_bytes())
}

/// A server definition as plain Rust data (safe to move into async code).
#[derive(Clone, Debug, Default)]
pub struct ServerDef {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub url: String,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: Vec<(String, String)>,
    pub auth_kind: String,
    pub auth_secret: String,
    pub auth_header: String,
    pub enabled: bool,
}

impl ServerDef {
    pub fn from_record(id: &str, o: &DataObject) -> ServerDef {
        let v = o.to_json();
        let auth = v.get("auth").cloned().unwrap_or(Value::Null);
        let mut env: Vec<(String, String)> = v
            .get("env")
            .and_then(|e| e.as_object())
            .map(|m| m.iter().map(|(k, x)| (k.clone(), x.as_str().unwrap_or("").to_string())).collect())
            .unwrap_or_default();
        env.sort();
        ServerDef {
            id: id.to_string(),
            name: s_of(&v, "name"),
            transport: s_of(&v, "transport"),
            url: s_of(&v, "url"),
            command: s_of(&v, "command"),
            args: v.get("args").and_then(|a| a.as_array()).map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default(),
            cwd: s_of(&v, "cwd"),
            env,
            auth_kind: { let k = s_of(&auth, "kind"); if k.is_empty() { "none".to_string() } else { k } },
            auth_secret: s_of(&auth, "secret"),
            auth_header: s_of(&auth, "header"),
            enabled: v.get("enabled").and_then(|e| e.as_bool()).unwrap_or(true),
        }
    }

    /// Changes when anything that affects the connection changes.
    pub fn signature(&self) -> String {
        sha256_hex(format!("{:?}", (&self.transport, &self.url, &self.command, &self.args, &self.cwd, &self.env, &self.auth_kind, &self.auth_secret, &self.auth_header)).as_bytes())
    }

    /// The vault names this server needs.
    pub fn secret_names(&self) -> Vec<String> {
        let mut n: Vec<String> = self.env.iter().map(|(_, v)| v.clone()).collect();
        if matches!(self.auth_kind.as_str(), "bearer" | "header") && !self.auth_secret.is_empty() {
            n.push(self.auth_secret.clone());
        }
        n.sort();
        n.dedup();
        n
    }

    pub fn label(&self) -> String {
        if self.name.is_empty() { self.id.clone() } else { self.name.clone() }
    }
}

/// The definition of a server, or a sentence.
pub fn server_def(id: &str) -> Result<ServerDef, String> {
    if !valid_id(id) {
        return Err(format!("'{}' is not a valid server id.", id));
    }
    let all = load_servers()?;
    if !all.has(id) {
        return Err(format!("There is no MCP server with id {}.", id));
    }
    Ok(ServerDef::from_record(id, &all.get_object(id)))
}

/// A program on PATH (with PATHEXT on Windows), or an absolute path to a file.
pub fn find_program(cmd: &str) -> Option<PathBuf> {
    let p = Path::new(cmd);
    if cmd.contains('/') || cmd.contains('\\') {
        return if p.is_absolute() && p.is_file() { Some(p.to_path_buf()) } else { None };
    }
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if std::env::consts::OS == "windows" {
        let pe = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
        let mut v = vec![String::new()];
        v.extend(pe.split(';').filter(|e| !e.is_empty()).map(|e| e.to_lowercase()));
        v
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for e in &exts {
            let c = dir.join(format!("{}{}", cmd, e));
            if c.is_file() && is_executable(&c) {
                return Some(c);
            }
        }
    }
    None
}

fn is_executable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).map(|m| m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        true
    }
}

/// An http(s) URL without credentials in it, or a sentence.
pub fn check_url(url: &str) -> Result<(), String> {
    let lower = url.trim().to_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return Err("An HTTP server's URL must start with http:// or https://.".to_string());
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        return Err("The URL has no host name.".to_string());
    }
    if host.contains('@') {
        return Err("Don't put a user name or password in the URL. Save the token in the vault and choose it as the server's auth.".to_string());
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("The URL can't contain spaces.".to_string());
    }
    Ok(())
}

fn valid_env_name(k: &str) -> bool {
    let mut c = k.chars();
    matches!(c.next(), Some(f) if f.is_ascii_alphabetic() || f == '_') && k.chars().all(|x| x.is_ascii_alphanumeric() || x == '_') && k.len() <= 128
}

fn valid_header_name(h: &str) -> bool {
    !h.is_empty() && h.len() <= 64 && h.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

/// Checks a definition from add_server and returns the stored record.
/// `old` is the record it replaces, if any (keeps added/by).
pub fn normalize_server(input: &Value, old: Option<&Value>, by: &str, vault_has: &dyn Fn(&str) -> bool) -> Result<Value, String> {
    let o = input.as_object().ok_or_else(|| "The server must be a JSON object.".to_string())?;
    let name = o.get("name").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Give the server a name (at most 80 characters).".to_string());
    }
    let transport = o.get("transport").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let mut rec = Map::new();
    rec.insert("name".into(), json!(name));
    rec.insert("transport".into(), json!(transport));
    let auth_in = o.get("auth").cloned().unwrap_or(Value::Null);
    let auth_kind = match auth_in.get("kind").and_then(|x| x.as_str()) {
        None | Some("") => "none".to_string(),
        Some(k) => k.to_string(),
    };
    let auth_secret = auth_in.get("secret").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let auth_header = auth_in.get("header").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    match transport.as_str() {
        "http" => {
            let url = o.get("url").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            check_url(&url)?;
            rec.insert("url".into(), json!(url));
            rec.insert("command".into(), json!(""));
            rec.insert("args".into(), json!([]));
            rec.insert("cwd".into(), json!(""));
        }
        "stdio" => {
            let command = o.get("command").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            if command.is_empty() {
                return Err("A stdio server needs the program to run.".to_string());
            }
            if find_program(&command).is_none() {
                return Err(format!("The program {} isn't on this computer's PATH (or isn't a file you can run). Install it, or give its full path.", command));
            }
            let args: Vec<String> = match o.get("args") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Array(a)) => {
                    let mut v = Vec::new();
                    for x in a {
                        match x.as_str() {
                            Some(s) => v.push(s.to_string()),
                            None => return Err("Each argument must be text.".to_string()),
                        }
                    }
                    v
                }
                _ => return Err("args must be a list of text.".to_string()),
            };
            if args.len() > MAX_ARGS {
                return Err(format!("A server can have at most {} arguments.", MAX_ARGS));
            }
            let cwd = o.get("cwd").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            if !cwd.is_empty() && !(Path::new(&cwd).is_absolute() && Path::new(&cwd).is_dir()) {
                return Err(format!("The working folder {} isn't a folder on this computer (give a full path).", cwd));
            }
            if auth_kind != "none" {
                return Err("A stdio server takes its secrets as environment variables, not auth. Leave auth at none.".to_string());
            }
            rec.insert("url".into(), json!(""));
            rec.insert("command".into(), json!(command));
            rec.insert("args".into(), json!(args));
            rec.insert("cwd".into(), json!(cwd));
        }
        _ => return Err("transport must be http or stdio.".to_string()),
    }
    // env: variable name -> vault name (never a value)
    let mut env = Map::new();
    match o.get("env") {
        None | Some(Value::Null) => {}
        Some(Value::Object(m)) => {
            for (k, v) in m {
                if !valid_env_name(k) {
                    return Err(format!("{} can't be an environment variable name.", k));
                }
                let n = v.as_str().unwrap_or("").trim().to_string();
                if !vault::valid_name(&n) {
                    return Err(format!("The environment variable {} must name a secret in the vault. {}", k, vault::NAME_RULE));
                }
                if !vault_has(&n) {
                    return Err(format!("The environment variable {} names the secret {}, which isn't in the vault.", k, n));
                }
                env.insert(k.clone(), json!(n));
            }
        }
        _ => return Err("env must be an object of variable name to secret name.".to_string()),
    }
    if !env.is_empty() && transport != "stdio" {
        return Err("Only a stdio server gets environment variables.".to_string());
    }
    rec.insert("env".into(), Value::Object(env));
    let mut auth = Map::new();
    match auth_kind.as_str() {
        "none" => {}
        "bearer" | "header" => {
            if !vault::valid_name(&auth_secret) {
                return Err(format!("Choose the vault secret that holds the server's token. {}", vault::NAME_RULE));
            }
            if !vault_has(&auth_secret) {
                return Err(format!("The secret {} isn't in the vault.", auth_secret));
            }
            auth.insert("secret".into(), json!(auth_secret));
            if auth_kind == "header" {
                if !valid_header_name(&auth_header) {
                    return Err("Give the name of the HTTP header that carries the token (for example X-Api-Key).".to_string());
                }
                let l = auth_header.to_lowercase();
                if ["host", "content-length", "content-type", "accept", "mcp-session-id", "mcp-protocol-version"].contains(&l.as_str()) {
                    return Err(format!("{} can't carry the token.", auth_header));
                }
                auth.insert("header".into(), json!(auth_header));
            }
        }
        "oauth" => return Err("OAuth sign-in isn't available yet. Use a bearer token from the vault for now.".to_string()),
        _ => return Err("auth.kind must be none, bearer, header or oauth.".to_string()),
    }
    auth.insert("kind".into(), json!(auth_kind));
    rec.insert("auth".into(), Value::Object(auth));
    let enabled = match o.get("enabled") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) if s == "true" || s == "false" => s == "true",
        _ => return Err("enabled must be true or false.".to_string()),
    };
    rec.insert("enabled".into(), json!(enabled));
    let now = now_ms();
    rec.insert("added".into(), old.and_then(|x| x.get("added")).cloned().unwrap_or(json!(now)));
    rec.insert("by".into(), old.and_then(|x| x.get("by")).cloned().unwrap_or(json!(by)));
    rec.insert("updated".into(), json!(now));
    Ok(Value::Object(rec))
}

// ---- the async runtime ----

static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn rt() -> &'static tokio::runtime::Runtime {
    RT.get_or_init(|| {
        // TLS for https servers: rustls with the ring provider (pure Rust
        // plus ring's C/asm; no OpenSSL, no aws-lc build).
        let _ = rustls::crypto::ring::default_provider().install_default();
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("automations-mcp")
            .enable_all()
            .build()
            .expect("could not start the MCP runtime")
    })
}

/// Runs a future on the MCP runtime and waits for it from this (command)
/// thread. Never called from inside the runtime.
pub fn block<F>(f: F) -> Result<F::Output, String>
where
    F: std::future::Future + Send + 'static,
    F::Output: Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    rt().spawn(async move {
        let _ = tx.send(f.await);
    });
    rx.recv().map_err(|_| "The MCP client stopped unexpectedly.".to_string())
}

// ---- connections ----

/// Notifications from a server that this client acts on.
#[derive(Clone)]
pub struct Handler {
    pub stale: Arc<AtomicBool>,
}

impl ClientHandler for Handler {
    fn on_tool_list_changed(&self, _context: NotificationContext<RoleClient>) -> impl std::future::Future<Output = ()> + Send + '_ {
        self.stale.store(true, Ordering::SeqCst);
        std::future::ready(())
    }
    fn get_info(&self) -> ClientConfig {
        ClientConfig::new(ClientCapabilities::default(), Implementation::new("newbound-automations", env!("CARGO_PKG_VERSION")))
            .with_protocol_version(ProtocolVersion::V_2025_11_25)
    }
}

type Svc = RunningService<RoleClient, Handler>;

/// True when the connection has ended: closed by us, or its service loop
/// stopped by itself (a stdio child died, the HTTP session ended).
fn dead(s: &Svc) -> bool {
    s.is_closed() || s.peer().is_transport_closed()
}

#[derive(Default)]
pub struct Conn {
    svc: Option<Svc>,
    sig: String,
    info: Value,
    tools: Option<(Instant, Vec<Value>)>,
    stale: Arc<AtomicBool>,
    last_error: String,
    started: Option<Instant>,
    died: Option<Instant>,
    deaths: u32,
    pid: Option<u32>,
    secrets: Vec<(String, String)>,
}

static CONNS: OnceLock<Mutex<HashMap<String, Arc<tokio::sync::Mutex<Conn>>>>> = OnceLock::new();

fn conns() -> std::sync::MutexGuard<'static, HashMap<String, Arc<tokio::sync::Mutex<Conn>>>> {
    CONNS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner())
}

fn conn(id: &str) -> Arc<tokio::sync::Mutex<Conn>> {
    conns().entry(id.to_string()).or_insert_with(|| Arc::new(tokio::sync::Mutex::new(Conn::default()))).clone()
}

/// Appends a line to mcp/<id>.log: owner-only, 1 MB, rotated once to .log.1.
pub fn append_log(dir: &Path, id: &str, line: &str) {
    use std::io::Write;
    let p = dir.join(format!("{}.log", id));
    if std::fs::metadata(&p).map(|m| m.len() >= LOG_LIMIT).unwrap_or(false) {
        let _ = std::fs::rename(&p, dir.join(format!("{}.log.1", id)));
    }
    let mut o = std::fs::OpenOptions::new();
    o.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    if let Ok(mut f) = o.open(&p) {
        let _ = writeln!(f, "{}", line);
    }
}

fn describe_init_error(def: &ServerDef, e: &str) -> String {
    let low = e.to_lowercase();
    if low.contains("401") || low.contains("unauthorized") || low.contains("auth required") || low.contains("authrequired") {
        return format!("{} asked for sign-in (HTTP 401). Save its token in the vault and choose it as the server's auth.", def.label());
    }
    if low.contains("403") || low.contains("forbidden") {
        return format!("{} refused the token (HTTP 403). Check that the token in the vault is right and has the needed permissions.", def.label());
    }
    format!("Could not connect to {}: {}", def.label(), e)
}

/// Starts a connection: resolves the server's secrets from the vault,
/// starts the transport and runs `initialize`.
async fn start(def: &ServerDef, stale: Arc<AtomicBool>) -> Result<(Svc, Option<u32>, Vec<(String, String)>), String> {
    let names = def.secret_names();
    let resolved = tokio::task::spawn_blocking(move || vault::resolve(&names))
        .await
        .map_err(|_| "The vault could not be read.".to_string())??;
    let secrets: Vec<(String, String)> = resolved.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let handler = Handler { stale };
    let limit = Duration::from_secs(CONNECT_SECS);
    let timed_out = || format!("{} didn't answer within {} s.", def.label(), CONNECT_SECS);
    match def.transport.as_str() {
        "http" => {
            use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
            use rmcp::transport::StreamableHttpClientTransport;
            let mut cfg = StreamableHttpClientTransportConfig::with_uri(def.url.clone());
            match def.auth_kind.as_str() {
                "bearer" => {
                    let v = resolved.get(&def.auth_secret).cloned().unwrap_or_default();
                    cfg = cfg.auth_header(v);
                }
                "header" => {
                    let v = resolved.get(&def.auth_secret).cloned().unwrap_or_default();
                    let name = http::HeaderName::from_bytes(def.auth_header.as_bytes()).map_err(|_| "The auth header name isn't valid.".to_string())?;
                    let mut value = http::HeaderValue::from_str(&v).map_err(|_| format!("The secret {} can't be sent in an HTTP header.", def.auth_secret))?;
                    value.set_sensitive(true);
                    let mut h = HashMap::new();
                    h.insert(name, value);
                    cfg = cfg.custom_headers(h);
                }
                _ => {}
            }
            let transport = StreamableHttpClientTransport::from_config(cfg);
            match tokio::time::timeout(limit, handler.serve(transport)).await {
                Err(_) => Err(timed_out()),
                Ok(Err(e)) => Err(redact(&describe_init_error(def, &e.to_string()), &secrets)),
                Ok(Ok(svc)) => Ok((svc, None, secrets)),
            }
        }
        "stdio" => {
            use process_wrap::tokio::*;
            use rmcp::transport::TokioChildProcess;
            let program = find_program(&def.command).ok_or_else(|| format!("The program {} isn't on this computer's PATH any more.", def.command))?;
            let mut cmd = tokio::process::Command::new(program);
            cmd.args(&def.args);
            let dir = mcp_dir()?;
            cmd.current_dir(if def.cwd.is_empty() { dir.clone() } else { PathBuf::from(&def.cwd) });
            for (k, n) in &def.env {
                cmd.env(k, resolved.get(n).cloned().unwrap_or_default());
            }
            let mut w = CommandWrap::from(cmd);
            #[cfg(unix)]
            {
                w.wrap(ProcessGroup::leader());
            }
            #[cfg(windows)]
            {
                // A Job Object, so stopping the server stops its whole tree.
                w.wrap(JobObject);
            }
            w.wrap(KillOnDrop);
            let (proc, stderr) = TokioChildProcess::builder(w)
                .stderr(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| format!("Could not start {}: {}", def.command, e))?;
            let pid = proc.id();
            if let Some(err) = stderr {
                let id = def.id.clone();
                let sec = secrets.clone();
                let d = dir.clone();
                tokio::spawn(async move {
                    use tokio::io::AsyncBufReadExt;
                    let mut lines = tokio::io::BufReader::new(err).lines();
                    while let Ok(Some(l)) = lines.next_line().await {
                        append_log(&d, &id, &redact(&l, &sec));
                    }
                });
            }
            append_log(&dir, &def.id, &format!("-- started {} (pid {})", def.command, pid.map(|p| p.to_string()).unwrap_or_default()));
            match tokio::time::timeout(limit, handler.serve(proc)).await {
                Err(_) => Err(timed_out()),
                Ok(Err(e)) => Err(redact(&describe_init_error(def, &e.to_string()), &secrets)),
                Ok(Ok(svc)) => Ok((svc, pid, secrets)),
            }
        }
        other => Err(format!("{} has an unknown transport ({}).", def.label(), other)),
    }
}

fn backoff_secs(deaths: u32) -> u64 {
    if deaths == 0 { 0 } else { (1u64 << (deaths - 1).min(6)).min(60) }
}

async fn stop_conn(g: &mut Conn) {
    if let Some(s) = g.svc.take() {
        let _ = tokio::time::timeout(Duration::from_secs(5), s.cancel()).await;
    }
    g.pid = None;
    g.tools = None;
}

/// A live connection's peer, starting or restarting it if needed.
async fn ensure(def: &ServerDef) -> Result<Peer<RoleClient>, String> {
    if !def.enabled {
        return Err(format!("{} is turned off. Turn it on in its settings first.", def.label()));
    }
    let c = conn(&def.id);
    let mut g = c.lock().await;
    let sig = def.signature();
    if g.sig != sig {
        stop_conn(&mut g).await;
        *g = Conn::default();
        g.sig = sig;
    }
    if let Some(s) = &g.svc {
        if !dead(s) {
            return Ok(s.peer().clone());
        }
        // It stopped (a stdio child died, or the HTTP session ended).
        let lived = g.started.map(|t| t.elapsed()).unwrap_or_default();
        if lived > Duration::from_secs(60) {
            g.deaths = 0;
        }
        g.deaths += 1;
        g.died = Some(Instant::now());
        g.last_error = format!("{} stopped; it is started again on next use.", def.label());
        append_log(&mcp_dir()?, &def.id, "-- the connection stopped");
        stop_conn(&mut g).await;
    }
    if let Some(died) = g.died {
        let wait = Duration::from_secs(backoff_secs(g.deaths)).saturating_sub(died.elapsed());
        if wait > Duration::from_secs(5) {
            return Err(format!("{} keeps stopping. It will be started again in {} s. Its log is runtime/automations/mcp/{}.log.", def.label(), wait.as_secs() + 1, def.id));
        }
        tokio::time::sleep(wait).await;
    }
    g.stale.store(false, Ordering::SeqCst);
    let stale = g.stale.clone();
    match start(def, stale).await {
        Ok((svc, pid, secrets)) => {
            g.info = svc.peer_info().map(|i| serde_json::to_value(&*i).unwrap_or(Value::Null)).unwrap_or(Value::Null);
            let peer = svc.peer().clone();
            g.svc = Some(svc);
            g.pid = pid;
            g.secrets = secrets;
            g.started = Some(Instant::now());
            g.last_error.clear();
            Ok(peer)
        }
        Err(e) => {
            g.last_error = e.clone();
            if def.transport == "stdio" {
                g.deaths += 1;
                g.died = Some(Instant::now());
            }
            Err(e)
        }
    }
}

/// Connects (again) now: closes any open connection first.
pub fn connect(def: &ServerDef) -> Result<Value, String> {
    let d = def.clone();
    block(async move {
        let c = conn(&d.id);
        {
            let mut g = c.lock().await;
            stop_conn(&mut g).await;
            g.died = None;
            g.deaths = 0;
        }
        ensure(&d).await?;
        let g = c.lock().await;
        Ok(g.info.clone())
    })?
}

/// Stops a server's connection (and its child process) and forgets it.
pub fn stop(id: &str) {
    let c = conns().remove(id);
    if let Some(c) = c {
        let _ = block(async move {
            let mut g = c.lock().await;
            stop_conn(&mut g).await;
        });
    }
}

/// What `servers` shows about a connection, without connecting.
pub fn status(def: &ServerDef) -> Value {
    let c = conns().get(&def.id).cloned();
    let mut st = json!({"connected": false, "state": if def.enabled { "not connected" } else { "off" }, "server_name": "", "server_version": "", "protocol_version": "", "tool_count": null, "last_error": "", "process_id": null});
    let c = match c {
        Some(c) => c,
        None => return st,
    };
    let g = match c.try_lock() {
        Ok(g) => g,
        Err(_) => {
            st["state"] = json!("connecting");
            return st;
        }
    };
    let open = g.svc.as_ref().map(|s| !dead(s)).unwrap_or(false);
    st["connected"] = json!(open);
    if open {
        st["state"] = json!("connected");
        st["process_id"] = json!(g.pid);
    } else if !g.last_error.is_empty() || g.svc.is_some() {
        st["state"] = json!("error");
    }
    let si = g.info.get("serverInfo").cloned().unwrap_or(Value::Null);
    st["server_name"] = json!(s_of(&si, "name"));
    st["server_version"] = json!(s_of(&si, "version"));
    st["protocol_version"] = json!(s_of(&g.info, "protocolVersion"));
    if let Some((_, t)) = &g.tools {
        st["tool_count"] = json!(t.len());
    }
    let mut err = g.last_error.clone();
    if g.svc.as_ref().map(dead).unwrap_or(false) && err.is_empty() {
        err = format!("{} stopped; it is started again on next use.", def.label());
    }
    st["last_error"] = json!(err);
    st
}

/// A tool as this app shows it, with its fingerprint.
pub fn tool_entry(t: &Value) -> Value {
    let name = s_of(t, "name");
    let input = t.get("inputSchema").cloned().unwrap_or(json!({}));
    let output = t.get("outputSchema").cloned().unwrap_or(Value::Null);
    json!({
        "name": name,
        "title": t.get("title").cloned().unwrap_or(Value::Null),
        "description": t.get("description").cloned().unwrap_or(Value::Null),
        "input_schema": input,
        "output_schema": output,
        "annotations": t.get("annotations").cloned().unwrap_or(Value::Null),
        "fingerprint": fingerprint(&name, &input, &output),
    })
}

async fn tools_async(def: &ServerDef, refresh: bool) -> Result<(Vec<Value>, bool), String> {
    let peer = ensure(def).await?;
    let c = conn(&def.id);
    {
        let g = c.lock().await;
        if let Some((at, t)) = &g.tools {
            if !refresh && !g.stale.load(Ordering::SeqCst) && at.elapsed() < Duration::from_secs(TOOLS_CACHE_SECS) {
                return Ok((t.clone(), true));
            }
        }
    }
    let list = match tokio::time::timeout(Duration::from_secs(30), peer.list_all_tools()).await {
        Err(_) => return Err(format!("{} didn't list its tools within 30 s.", def.label())),
        Ok(Err(e)) => return Err(format!("{} couldn't list its tools: {}", def.label(), e)),
        Ok(Ok(l)) => l,
    };
    let tools: Vec<Value> = list.iter().map(|t| tool_entry(&serde_json::to_value(t).unwrap_or(Value::Null))).collect();
    let mut g = c.lock().await;
    g.stale.store(false, Ordering::SeqCst);
    g.tools = Some((Instant::now(), tools.clone()));
    Ok((tools, false))
}

/// The server's tools (cached 5 minutes unless refresh, or the server said
/// its list changed). Returns (tools, from_cache).
pub fn tools(def: &ServerDef, refresh: bool) -> Result<(Vec<Value>, bool), String> {
    let d = def.clone();
    block(async move { tools_async(&d, refresh).await })?
}

// ---- arguments ----

fn type_word(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "true/false",
        Value::Number(_) => "a number",
        Value::String(_) => "text",
        Value::Array(_) => "a list",
        Value::Object(_) => "an object",
    }
}

fn type_ok(t: &str, v: &Value) -> bool {
    match t {
        "object" => v.is_object(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "boolean" => v.is_boolean(),
        "null" => v.is_null(),
        "number" => v.is_number(),
        "integer" => v.is_i64() || v.is_u64() || v.as_f64().map(|f| f.fract() == 0.0).unwrap_or(false),
        _ => true,
    }
}

fn type_name(t: &str) -> &str {
    match t {
        "object" => "an object",
        "array" => "a list",
        "string" => "text",
        "boolean" => "true or false",
        "null" => "null",
        "number" => "a number",
        "integer" => "a whole number",
        other => other,
    }
}

fn check_value(tool: &str, path: &str, schema: &Value, v: &Value) -> Result<(), String> {
    let s = match schema.as_object() {
        Some(s) => s,
        None => return Ok(()),
    };
    let what = if path.is_empty() { format!("The arguments of {}", tool) } else { format!("The argument {} of {}", path, tool) };
    if let Some(t) = s.get("type") {
        let types: Vec<String> = match t {
            Value::String(x) => vec![x.clone()],
            Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect(),
            _ => Vec::new(),
        };
        if !types.is_empty() && !types.iter().any(|x| type_ok(x, v)) {
            let want: Vec<&str> = types.iter().map(|x| type_name(x)).collect();
            return Err(format!("{} must be {}, not {}.", what, want.join(" or "), type_word(v)));
        }
    }
    if let Some(Value::Array(options)) = s.get("enum") {
        if !options.contains(v) {
            let shown: Vec<String> = options.iter().take(20).map(|o| o.as_str().map(|x| x.to_string()).unwrap_or_else(|| o.to_string())).collect();
            return Err(format!("{} must be one of: {}.", what, shown.join(", ")));
        }
    }
    if let Some(c) = s.get("const") {
        if c != v {
            return Err(format!("{} must be {}.", what, c));
        }
    }
    if let Value::Object(m) = v {
        if let Some(Value::Array(req)) = s.get("required") {
            for r in req {
                if let Some(r) = r.as_str() {
                    if !m.contains_key(r) {
                        let full = if path.is_empty() { r.to_string() } else { format!("{}.{}", path, r) };
                        return Err(format!("{} needs the argument {}.", tool, full));
                    }
                }
            }
        }
        let props = s.get("properties").and_then(|p| p.as_object());
        for (k, x) in m {
            let full = if path.is_empty() { k.clone() } else { format!("{}.{}", path, k) };
            match props.and_then(|p| p.get(k)) {
                Some(ps) => check_value(tool, &full, ps, x)?,
                None => {
                    if s.get("additionalProperties") == Some(&Value::Bool(false)) {
                        return Err(format!("{} has no argument {}.", tool, full));
                    }
                }
            }
        }
    }
    if let (Value::Array(a), Some(items)) = (v, s.get("items")) {
        for (i, x) in a.iter().enumerate() {
            check_value(tool, &format!("{}[{}]", path, i), items, x)?;
        }
    }
    Ok(())
}

/// Checks a tool's arguments against its input schema. Covered: type
/// (including lists of types and "integer"), enum, const, required,
/// properties (nested), additionalProperties: false, and array items.
/// Not covered: $ref, oneOf/anyOf/allOf, formats, patterns, ranges and
/// lengths; the server checks those itself.
pub fn check_args(tool: &str, schema: &Value, args: &Value) -> Result<(), String> {
    if !args.is_object() {
        return Err(format!("The arguments of {} must be an object.", tool));
    }
    check_value(tool, "", schema, args)
}

// ---- results ----

/// The reply fields for a tool result: ok, structured, text, content
/// (images and audio as {type, mime_type, bytes}, never their data), error.
pub fn map_result(r: &Value) -> Map<String, Value> {
    use base64::Engine as _;
    let mut texts: Vec<String> = Vec::new();
    let mut content: Vec<Value> = Vec::new();
    if let Some(items) = r.get("content").and_then(|c| c.as_array()) {
        for it in items {
            let ty = s_of(it, "type");
            match ty.as_str() {
                "text" => {
                    let t = s_of(it, "text");
                    texts.push(t.clone());
                    content.push(json!({"type": "text", "text": t}));
                }
                "image" | "audio" => {
                    let data = s_of(it, "data");
                    let bytes = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map(|b| b.len()).unwrap_or(data.len() * 3 / 4);
                    content.push(json!({"type": ty, "mime_type": s_of(it, "mimeType"), "bytes": bytes}));
                }
                "resource" => {
                    let res = it.get("resource").cloned().unwrap_or(Value::Null);
                    let mut o = json!({"type": "resource", "uri": s_of(&res, "uri"), "mime_type": s_of(&res, "mimeType")});
                    if let Some(t) = res.get("text").and_then(|t| t.as_str()) {
                        o["text"] = json!(t);
                        texts.push(t.to_string());
                    } else if let Some(b) = res.get("blob").and_then(|b| b.as_str()) {
                        o["bytes"] = json!(base64::engine::general_purpose::STANDARD.decode(b.as_bytes()).map(|x| x.len()).unwrap_or(0));
                    }
                    content.push(o);
                }
                "resource_link" => {
                    content.push(json!({"type": "resource_link", "uri": s_of(it, "uri"), "name": s_of(it, "name"), "mime_type": s_of(it, "mimeType")}));
                }
                other => content.push(json!({"type": other})),
            }
        }
    }
    let is_error = r.get("isError").and_then(|b| b.as_bool()).unwrap_or(false);
    let text = texts.join("\n");
    let mut m = Map::new();
    m.insert("ok".into(), json!(!is_error));
    m.insert("structured".into(), r.get("structuredContent").cloned().unwrap_or(Value::Null));
    m.insert("text".into(), json!(text));
    m.insert("content".into(), Value::Array(content));
    if is_error {
        m.insert("error".into(), json!(if text.trim().is_empty() { "The tool reported an error.".to_string() } else { text }));
    }
    m
}

pub const CHANGED: &str = "{tool} on {server} changed since this automation was saved. Open the automation, check the step, and save it again.";

/// The `call` reply fields, or a sentence for a refusal (before any call).
/// With a fingerprint the tool list is fetched fresh first; without one
/// (a test call from the editor) the 5-minute cache is used.
pub fn call(def: &ServerDef, tool: &str, args: Value, want_fp: Option<String>, timeout: Duration) -> Result<Map<String, Value>, String> {
    let d = def.clone();
    let tool = tool.to_string();
    block(async move {
        // With a fingerprint (a saved step) the definition is listed fresh, so
        // a tool changed without a list_changed notice is still caught.
        let (tools, _) = tools_async(&d, want_fp.is_some()).await?;
        let t = tools
            .iter()
            .find(|t| s_of(t, "name") == tool)
            .ok_or_else(|| format!("{} has no tool named {} (any more).", d.label(), tool))?;
        if let Some(fp) = want_fp {
            if s_of(t, "fingerprint") != fp {
                return Err(CHANGED.replace("{tool}", &tool).replace("{server}", &d.label()));
            }
        }
        let args = if args.is_null() { json!({}) } else { args };
        check_args(&tool, t.get("input_schema").unwrap_or(&json!({})), &args)?;
        let started = Instant::now();
        let mut attempt = 0;
        loop {
            attempt += 1;
            let peer = ensure(&d).await?;
            let mut p = CallToolRequestParams::new(tool.clone());
            p.arguments = args.as_object().cloned();
            let res = tokio::time::timeout(timeout, peer.call_tool_once(p)).await;
            let ms = started.elapsed().as_millis() as i64;
            let mut m = match res {
                Err(_) => {
                    let mut m = Map::new();
                    m.insert("ok".into(), json!(false));
                    m.insert("error".into(), json!(format!("{} on {} timed out after {} s.", tool, d.label(), timeout.as_secs())));
                    m.insert("structured".into(), Value::Null);
                    m.insert("text".into(), json!(""));
                    m.insert("content".into(), json!([]));
                    m
                }
                Ok(Err(ServiceError::TransportSend(_))) if attempt == 1 && d.transport == "stdio" => {
                    // The request never reached the server (its process had
                    // stopped): start it again and send once more.
                    continue;
                }
                Ok(Err(e)) => {
                    let secrets = conn(&d.id).lock().await.secrets.clone();
                    return Err(redact(&format!("Calling {} on {} failed: {}", tool, d.label(), e), &secrets));
                }
                Ok(Ok(CallToolResponse::Complete(r))) => map_result(&serde_json::to_value(&r).unwrap_or(Value::Null)),
                Ok(Ok(CallToolResponse::InputRequired(_))) => {
                    let mut m = Map::new();
                    m.insert("ok".into(), json!(false));
                    m.insert("error".into(), json!(format!("{} asked for more input while it ran; automations can't answer a server's questions.", tool)));
                    m
                }
                Ok(Ok(_)) => {
                    let mut m = Map::new();
                    m.insert("ok".into(), json!(false));
                    m.insert("error".into(), json!(format!("{} started a long-running task; automations don't follow tasks yet.", tool)));
                    m
                }
            };
            m.insert("ms".into(), json!(ms));
            m.insert("server".into(), json!(d.id));
            m.insert("tool".into(), json!(tool));
            return Ok(m);
        }
    })?
}

/// The checks test_mcp runs (and the unit tests): (check, passed). Pure
/// functions only; nothing connects anywhere.
pub fn self_checks() -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut check = |name: &str, ok: bool| out.push((name.to_string(), ok));

    let a = json!({"type": "object", "properties": {"b": {"type": "string"}, "a": {"type": "integer"}}});
    let b: Value = serde_json::from_str(r#"{"properties":{"a":{"type":"integer"},"b":{"type":"string"}},"type":"object"}"#).unwrap();
    check("canonical JSON sorts keys and has no whitespace", canonical(&b) == r#"{"properties":{"a":{"type":"integer"},"b":{"type":"string"}},"type":"object"}"#);
    check("the fingerprint ignores key order", fingerprint("echo", &a, &Value::Null) == fingerprint("echo", &b, &Value::Null));
    check("the fingerprint changes with the schema", fingerprint("echo", &a, &Value::Null) != fingerprint("echo", &json!({"type": "object"}), &Value::Null));
    check("the fingerprint changes with the name", fingerprint("echo", &a, &Value::Null) != fingerprint("echo2", &a, &Value::Null));
    check("the fingerprint is 64 hex characters", fingerprint("x", &a, &Value::Null).len() == 64);

    let schema = json!({"type": "object", "required": ["title"], "additionalProperties": false, "properties": {
        "title": {"type": "string"}, "count": {"type": "integer"}, "mode": {"enum": ["fast", "slow"]},
        "labels": {"type": "array", "items": {"type": "string"}}, "repo": {"type": "object", "required": ["owner"], "properties": {"owner": {"type": "string"}}}}});
    let msg = |args: Value| check_args("create_issue", &schema, &args).err().unwrap_or_default();
    check("valid arguments pass", check_args("create_issue", &schema, &json!({"title": "x", "count": 2, "mode": "fast", "labels": ["a"], "repo": {"owner": "o"}})).is_ok());
    check("a missing required field is named", msg(json!({})).contains("needs the argument title"));
    check("a wrong type is named", msg(json!({"title": "x", "count": "two"})).contains("count"));
    check("2.0 counts as an integer, 2.5 doesn't", check_args("t", &json!({"properties": {"n": {"type": "integer"}}}), &json!({"n": 2.0})).is_ok() && check_args("t", &json!({"properties": {"n": {"type": "integer"}}}), &json!({"n": 2.5})).is_err());
    check("enum is checked", msg(json!({"title": "x", "mode": "medium"})).contains("one of: fast, slow"));
    check("unknown fields are refused when additionalProperties is false", msg(json!({"title": "x", "zzz": 1})).contains("no argument zzz"));
    check("nested required fields are named with their path", msg(json!({"title": "x", "repo": {}})).contains("repo.owner"));
    check("array items are checked", msg(json!({"title": "x", "labels": ["a", 3]})).contains("labels[1]"));
    check("arguments must be an object", check_args("t", &json!({}), &json!([1])).is_err());

    let r = json!({"content": [{"type": "text", "text": "one"}, {"type": "image", "data": "aGVsbG8=", "mimeType": "image/png"}, {"type": "text", "text": "two"}], "structuredContent": {"a": 1}});
    let m = map_result(&r);
    let shown = Value::Object(m.clone()).to_string();
    check("text items are joined with a newline", m.get("text") == Some(&json!("one\ntwo")));
    check("images become {type, mime_type, bytes} with no data", m["content"][1] == json!({"type": "image", "mime_type": "image/png", "bytes": 5}) && !shown.contains("aGVsbG8"));
    check("structured content is kept", m.get("structured") == Some(&json!({"a": 1})));
    let e = map_result(&json!({"content": [{"type": "text", "text": "boom"}], "isError": true}));
    check("isError gives ok false with the text as the error", e.get("ok") == Some(&json!(false)) && e.get("error") == Some(&json!("boom")));

    let secrets = vec![("gh".to_string(), "s3cr3t/value".to_string())];
    let red = redact("token s3cr3t/value and czNjcjN0L3ZhbHVl and s3cr3t%2Fvalue", &secrets);
    check("secret values are redacted, also in base64 and URL-encoded", !red.contains("s3cr3t") && !red.contains("czNjcjN0") && red.contains("••••(gh)"));

    check("http and https URLs pass", check_url("https://mcp.example.com/mcp").is_ok() && check_url("http://127.0.0.1:9/mcp").is_ok());
    check("file:, ftp: and other URLs are refused", check_url("file:///etc/passwd").is_err() && check_url("ftp://x").is_err() && check_url("mcp.example.com").is_err());
    check("credentials in a URL are refused", check_url("https://user:pw@example.com/").is_err());
    check("a program that isn't on PATH is not found", find_program("no-such-program-automations-test").is_none());
    check("a relative path to a program is refused", find_program("./run.sh").is_none());

    let has = |n: &str| n == "gh";
    let ok = normalize_server(&json!({"name": "GitHub", "transport": "http", "url": "https://x.test/mcp", "auth": {"kind": "bearer", "secret": "gh"}}), None, "admin", &has);
    check("a valid http server is accepted", ok.as_ref().map(|r| r["auth"]["secret"] == json!("gh") && r["enabled"] == json!(true)).unwrap_or(false));
    check("an auth secret that isn't in the vault is refused", normalize_server(&json!({"name": "G", "transport": "http", "url": "https://x.test", "auth": {"kind": "bearer", "secret": "nope"}}), None, "admin", &has).is_err());
    check("a stdio command not on PATH is refused", normalize_server(&json!({"name": "S", "transport": "stdio", "command": "no-such-program-automations-test"}), None, "admin", &has).is_err());
    check("an unknown transport is refused", normalize_server(&json!({"name": "S", "transport": "sse", "url": "https://x"}), None, "admin", &has).is_err());

    let tmp = std::env::temp_dir().join(format!("au-mcp-log-{}-{}", std::process::id(), vault::rand_hex()));
    let _ = std::fs::create_dir_all(&tmp);
    let big = "x".repeat(4096);
    for _ in 0..300 {
        append_log(&tmp, "srv", &big);
    }
    let main = std::fs::metadata(tmp.join("srv.log")).map(|m| m.len()).unwrap_or(0);
    let old = std::fs::metadata(tmp.join("srv.log.1")).map(|m| m.len()).unwrap_or(0);
    check("the server log is capped at 1 MB and rotated once", main <= LOG_LIMIT && old >= LOG_LIMIT && !tmp.join("srv.log.2").exists());
    let _ = std::fs::remove_dir_all(&tmp);

    check("backoff is 1, 2, 4 ... and at most 60 s", backoff_secs(1) == 1 && backoff_secs(2) == 2 && backoff_secs(3) == 4 && backoff_secs(10) == 60);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_checks_pass() {
        for (name, ok) in self_checks() {
            assert!(ok, "{}", name);
        }
    }
}

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        client()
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

pub fn client() -> DataObject {
let all = match load_servers() {
    Ok(a) => a,
    Err(e) => return reply_err(&e),
};
let mut connected = 0;
let ids = all.get_keys();
for id in &ids {
    let def = ServerDef::from_record(id, &all.get_object(id));
    if status(&def)["connected"] == json!(true) {
        connected += 1;
    }
}
let mut o = DataObject::new();
o.put_int("servers", ids.len() as i64);
o.put_int("connected", connected);
o.put_string("protocol_version", PROTOCOL);
flat_ok(o)

}
