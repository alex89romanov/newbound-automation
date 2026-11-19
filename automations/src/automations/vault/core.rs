use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use crate::automations::engine::files::*;
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use chacha20poly1305::aead::{Aead, Payload};
use base64::Engine as _;
use zeroize::{Zeroize, Zeroizing};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

// The vault (00-COMMON section 4.5, 3-VAULT-MCP V1).
//
// runtime/automations/vault.json holds every secret encrypted with
// XChaCha20-Poly1305 under one 256-bit key. The secret's name is the AEAD's
// associated data, so a ciphertext moved to another name doesn't decrypt.
// The key lives in the OS keychain (macOS Keychain, Windows Credential
// Manager, the Secret Service on Linux) when one works, else in
// runtime/automations/vault.key. vault.json records which, and the vault
// never switches by itself: a key that can't be read fails every call.
//
// No command returns a value. Only the engine gets values, through
// resolve(), just before a step runs. The MCP client resolves its servers'
// auth and env names the same way, inside this instance.

/// Keychain service name; the account is a hash of the instance's folder.
pub const SERVICE: &str = "newbound-automations";
/// Forces the key store when a vault is first made: "file" or "keychain".
/// Tests set "file" so they never touch the OS keychain.
pub const KEY_STORE_ENV: &str = "NEWBOUND_AUTOMATIONS_KEY_STORE";
pub const KINDS: [&str; 5] = ["token", "password", "header", "oauth", "other"];
pub const MIN_VALUE: usize = 4;
pub const MAX_VALUE: usize = 64 * 1024;
pub const MAX_NOTE: usize = 1000;

const VAULT_FILE: &str = "vault.json";
const KEY_FILE: &str = "vault.key";

static LOCK: Mutex<()> = Mutex::new(());

/// One vault operation at a time in this process (read, change, write).
pub fn lock() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// 1-48 of [a-z0-9_].
pub fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 48 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

// Never echoes the text: a value pasted into the name field must not come back.
pub const NAME_RULE: &str = "A secret name is 1 to 48 lowercase letters, digits and _ (for example github_token).";

// ---- where the key is kept ----

/// Where a vault key can be kept besides the key file.
pub trait Keychain {
    /// The key, None if there is no entry, or a sentence when the keychain can't be used.
    fn get(&self, account: &str) -> Result<Option<Vec<u8>>, String>;
    fn set(&self, account: &str, key: &[u8]) -> Result<(), String>;
}

/// The OS keychain through the keyring crate.
pub struct OsKeychain {
    pub service: String,
}

impl Keychain for OsKeychain {
    fn get(&self, account: &str) -> Result<Option<Vec<u8>>, String> {
        let e = keyring::Entry::new(&self.service, account).map_err(|e| e.to_string())?;
        match e.get_secret() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }
    fn set(&self, account: &str, key: &[u8]) -> Result<(), String> {
        let e = keyring::Entry::new(&self.service, account).map_err(|e| e.to_string())?;
        e.set_secret(key).map_err(|e| e.to_string())
    }
}

pub fn os_keychain() -> OsKeychain {
    OsKeychain { service: SERVICE.to_string() }
}

/// The keychain account of the vault in `dir`: a hash of the instance's
/// runtime folder, so two instances on one machine never share a key.
pub fn account_for(dir: &Path) -> String {
    use sha2::{Digest, Sha256};
    let p = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let runtime = p.parent().map(|x| x.to_path_buf()).unwrap_or(p);
    let h = Sha256::digest(runtime.to_string_lossy().as_bytes());
    h.iter().take(16).map(|b| format!("{:02x}", b)).collect()
}

// ---- files ----

/// 16 random hex characters (temp file names, test values). Works without
/// the server's globals, so unit tests can use it too.
pub fn rand_hex() -> String {
    let mut b = [0u8; 8];
    let _ = getrandom::getrandom(&mut b);
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

/// Writes a file only its owner can read (0600 from creation on Unix; on
/// Windows the user profile's ACL protects it), atomically.
pub fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("{} has no folder.", path.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = dir.join(format!(".{}.{}.tmp", name, rand_hex()));
    let res = (|| -> std::io::Result<()> {
        let mut f = create_private(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Could not write {}: {}", path.display(), e));
    }
    Ok(())
}

/// A new file, owner read/write only from the moment it exists.
pub fn create_private(path: &Path) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)
}

fn load_vault(dir: &Path) -> Result<Option<DataObject>, String> {
    let p = dir.join(VAULT_FILE);
    if !p.is_file() {
        return Ok(None);
    }
    let v = read_json(&p)?;
    let ver = v.try_get_int("version").unwrap_or(0);
    if ver != 1 {
        return Err(format!("{} has version {}, which this app can't read.", p.display(), ver));
    }
    Ok(Some(v))
}

fn save_vault(dir: &Path, v: &DataObject) -> Result<(), String> {
    write_private(&dir.join(VAULT_FILE), v.to_string().as_bytes())
}

fn entries_of(v: &DataObject) -> DataObject {
    v.try_get_object("entries").unwrap_or_else(|_| DataObject::new())
}

/// "keychain", "file", or "none" before the first secret is saved.
pub fn key_store_of(dir: &Path) -> Result<String, String> {
    Ok(match load_vault(dir)? {
        Some(v) => v.try_get_string("key_store").unwrap_or_default(),
        None => "none".to_string(),
    })
}

// ---- the key ----

type Key = Zeroizing<[u8; 32]>;

fn random_key() -> Result<Key, String> {
    let mut k = Zeroizing::new([0u8; 32]);
    getrandom::getrandom(&mut k[..]).map_err(|e| format!("Could not make a random key: {}", e))?;
    Ok(k)
}

fn key_from(bytes: &[u8]) -> Option<Key> {
    if bytes.len() != 32 {
        return None;
    }
    let mut k = Zeroizing::new([0u8; 32]);
    k.copy_from_slice(bytes);
    Some(k)
}

fn write_key_file(dir: &Path, key: &Key) -> Result<(), String> {
    let p = dir.join(KEY_FILE);
    let _ = std::fs::remove_file(&p);
    let mut text = Zeroizing::new(base64::engine::general_purpose::STANDARD.encode(&key[..]));
    text.push('\n');
    let res = create_private(&p).and_then(|mut f| {
        f.write_all(text.as_bytes())?;
        f.sync_all()
    });
    res.map_err(|e| format!("Could not write the vault key {}: {}", p.display(), e))
}

fn read_key_file(dir: &Path) -> Result<Key, String> {
    let p = dir.join(KEY_FILE);
    let text = Zeroizing::new(std::fs::read_to_string(&p).map_err(|e| e.to_string())?);
    let raw = Zeroizing::new(
        base64::engine::general_purpose::STANDARD.decode(text.trim()).map_err(|_| "it isn't a key".to_string())?,
    );
    key_from(&raw).ok_or_else(|| "it isn't a 256-bit key".to_string())
}

/// Which store a new vault should use: KEY_STORE_ENV ("file" or
/// "keychain"), else "" (the keychain if it works, else the file).
pub fn wanted_store() -> String {
    std::env::var(KEY_STORE_ENV).unwrap_or_default().trim().to_lowercase()
}

/// Puts a new key in the keychain and reads it back; any failure is a sentence.
fn key_to_keychain(kc: &dyn Keychain, account: &str, key: &Key) -> Result<(), String> {
    kc.set(account, &key[..])?;
    match kc.get(account)? {
        Some(back) if back.len() == 32 && back[..] == key[..] => Ok(()),
        _ => Err("the keychain didn't give the key back".to_string()),
    }
}

/// Makes the vault: a new key in the keychain (or vault.key), recorded in
/// vault.json. Only when there is no vault, or it has no secrets.
fn create_vault(dir: &Path, kc: &dyn Keychain, want: &str) -> Result<(DataObject, Key), String> {
    let key = random_key()?;
    let mut store = "file";
    if want != "file" {
        match key_to_keychain(kc, &account_for(dir), &key) {
            Ok(()) => store = "keychain",
            Err(e) => {
                if want == "keychain" {
                    return Err(format!("The OS keychain can't hold the vault key ({}), and {} asks for it.", e, KEY_STORE_ENV));
                }
                eprintln!("automations.vault: the OS keychain isn't usable ({}); the key goes in vault.key", e);
            }
        }
    }
    if store == "file" {
        write_key_file(dir, &key)?;
    } else {
        let _ = std::fs::remove_file(dir.join(KEY_FILE));
    }
    let mut v = DataObject::new();
    v.put_int("version", 1);
    v.put_string("key_store", store);
    v.put_int("created", now_ms());
    v.put_object("entries", DataObject::new());
    save_vault(dir, &v)?;
    Ok((v, key))
}

/// The sentence every vault call answers when the key is gone.
pub fn key_lost(store: &str, count: usize, why: &str) -> String {
    let n = if count == 1 { "the 1 saved secret".to_string() } else { format!("the {} saved secrets", count) };
    if store == "keychain" {
        format!("The vault key is kept in this computer's keychain (service {}), but it can't be read now ({}), so {} can't be opened. Unlock the keychain or sign in to the desktop session, then try again. Automations won't make a new key, because that would lose every saved secret.", SERVICE, why, n)
    } else {
        format!("The vault key file runtime/automations/vault.key is missing or unreadable ({}), so {} can't be opened. Restore that file from a backup. Automations won't make a new key, because that would lose every saved secret.", why, n)
    }
}

/// The vault and its key. With `create` (the store a new vault should
/// use), a missing vault is made; without, None means there is no vault yet.
fn open(dir: &Path, kc: &dyn Keychain, create: Option<&str>) -> Result<Option<(DataObject, Key)>, String> {
    let v = match load_vault(dir)? {
        Some(v) => v,
        None => {
            return match create {
                Some(want) => create_vault(dir, kc, want).map(Some),
                None => Ok(None),
            };
        }
    };
    let store = v.try_get_string("key_store").unwrap_or_default();
    let count = entries_of(&v).clone().keys().len();
    let got: Result<Key, String> = match store.as_str() {
        "file" => read_key_file(dir),
        "keychain" => match kc.get(&account_for(dir)) {
            Ok(Some(b)) => key_from(&Zeroizing::new(b)).ok_or_else(|| "the keychain entry isn't a 256-bit key".to_string()),
            Ok(None) => Err("there is no entry for this instance".to_string()),
            Err(e) => Err(e),
        },
        other => return Err(format!("vault.json names a key store this app doesn't know ({}).", other)),
    };
    match got {
        Ok(k) => Ok(Some((v, k))),
        Err(why) => {
            if let (0, Some(want)) = (count, create) {
                // Nothing is encrypted yet, so a new key loses nothing.
                return create_vault(dir, kc, want).map(Some);
            }
            Err(key_lost(&store, count, &why))
        }
    }
}

// ---- encryption ----

pub fn encrypt(key: &[u8; 32], name: &str, value: &[u8]) -> Result<(String, String), String> {
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| "bad key length".to_string())?;
    let mut nb = [0u8; 24];
    getrandom::getrandom(&mut nb).map_err(|e| format!("Could not make a random nonce: {}", e))?;
    let nonce = XNonce::try_from(&nb[..]).map_err(|_| "bad nonce length".to_string())?;
    let ct = cipher
        .encrypt(&nonce, Payload { msg: value, aad: name.as_bytes() })
        .map_err(|_| "The secret could not be encrypted.".to_string())?;
    let b = base64::engine::general_purpose::STANDARD;
    Ok((b.encode(nb), b.encode(ct)))
}

pub fn decrypt(key: &[u8; 32], name: &str, nonce_b64: &str, ct_b64: &str) -> Result<Zeroizing<Vec<u8>>, String> {
    let bad = || format!("The secret {} can't be decrypted: its stored copy was changed, or belongs to another name or key.", name);
    let b = base64::engine::general_purpose::STANDARD;
    let nb = b.decode(nonce_b64).map_err(|_| bad())?;
    let ct = b.decode(ct_b64).map_err(|_| bad())?;
    let nonce = XNonce::try_from(&nb[..]).map_err(|_| bad())?;
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| bad())?;
    cipher
        .decrypt(&nonce, Payload { msg: &ct, aad: name.as_bytes() })
        .map(Zeroizing::new)
        .map_err(|_| bad())
}

// ---- operations (dir = runtime/automations; tests pass a temp folder) ----

/// An entry without its nonce and ciphertext.
pub fn public_entry(name: &str, e: &DataObject) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("name", name);
    for k in ["kind", "note", "by"] {
        o.put_string(k, &e.try_get_string(k).unwrap_or_default());
    }
    for k in ["created", "updated"] {
        o.put_int(k, e.try_get_int(k).unwrap_or(0));
    }
    o
}

/// Stores (creates or replaces) a secret. The reply never holds the value.
/// `want` is the key store for a new vault (see wanted_store).
pub fn set_in(dir: &Path, kc: &dyn Keychain, want: &str, name: &str, kind: &str, value: &str, note: &str, by: &str) -> Result<DataObject, String> {
    if !valid_name(name) {
        return Err(NAME_RULE.to_string());
    }
    if !KINDS.contains(&kind) {
        return Err(format!("The kind must be one of {}.", KINDS.join(", ")));
    }
    if value.len() < MIN_VALUE {
        return Err(format!("A secret value must be at least {} bytes long.", MIN_VALUE));
    }
    if value.len() > MAX_VALUE {
        return Err(format!("A secret value can be at most {} KB.", MAX_VALUE / 1024));
    }
    if note.len() > MAX_NOTE {
        return Err(format!("The note can be at most {} characters.", MAX_NOTE));
    }
    let (mut v, key) = open(dir, kc, Some(want))?.ok_or_else(|| "The vault could not be made.".to_string())?;
    let (nonce, ct) = encrypt(&key, name, value.as_bytes())?;
    let mut entries = entries_of(&v);
    let now = now_ms();
    let replaced = entries.has(name);
    let created = if replaced { entries.get_object(name).try_get_int("created").unwrap_or(now) } else { now };
    let mut e = DataObject::new();
    e.put_string("kind", kind);
    e.put_string("note", note);
    e.put_int("created", created);
    e.put_int("updated", now);
    e.put_string("by", by);
    e.put_string("nonce", &nonce);
    e.put_string("ciphertext", &ct);
    entries.put_object(name, e.clone());
    v.put_object("entries", entries);
    save_vault(dir, &v)?;
    let mut o = public_entry(name, &e);
    o.put_boolean("replaced", replaced);
    o.put_string("key_store", &v.try_get_string("key_store").unwrap_or_default());
    Ok(o)
}

/// The public entries, sorted by name, and the key store. Checks the key.
pub fn list_in(dir: &Path, kc: &dyn Keychain) -> Result<(String, Vec<DataObject>), String> {
    let (v, _key) = match open(dir, kc, None)? {
        Some(x) => x,
        None => return Ok(("none".to_string(), Vec::new())),
    };
    let entries = entries_of(&v);
    let mut names: Vec<String> = entries.clone().keys();
    names.sort();
    let out = names.iter().map(|n| public_entry(n, &entries.get_object(n))).collect();
    Ok((v.try_get_string("key_store").unwrap_or_default(), out))
}

/// Removes a secret. Ok(false) when there was none. Checks the key first,
/// so a vault with a lost key is never changed.
pub fn delete_in(dir: &Path, kc: &dyn Keychain, name: &str) -> Result<bool, String> {
    if !valid_name(name) {
        return Err(NAME_RULE.to_string());
    }
    let (mut v, _key) = match open(dir, kc, None)? {
        Some(x) => x,
        None => return Ok(false),
    };
    let mut entries = entries_of(&v);
    if !entries.has(name) {
        return Ok(false);
    }
    entries.remove_property(name);
    v.put_object("entries", entries);
    save_vault(dir, &v)?;
    Ok(true)
}

/// True if the vault has a secret by that name (no key needed).
pub fn exists_in(dir: &Path, name: &str) -> bool {
    match load_vault(dir) {
        Ok(Some(v)) => entries_of(&v).has(name),
        _ => false,
    }
}

/// The values of the named secrets. Fails on the first unknown name.
pub fn resolve_in(dir: &Path, kc: &dyn Keychain, names: &[String]) -> Result<HashMap<String, String>, String> {
    let mut out = HashMap::new();
    if names.is_empty() {
        return Ok(out);
    }
    for n in names {
        if !valid_name(n) {
            return Err(NAME_RULE.to_string());
        }
    }
    let (v, key) = match open(dir, kc, None)? {
        Some(x) => x,
        None => return Err(format!("There is no secret named {} in the vault.", names[0])),
    };
    let entries = entries_of(&v);
    for n in names {
        if out.contains_key(n) {
            continue;
        }
        if !entries.has(n) {
            return Err(format!("There is no secret named {} in the vault.", n));
        }
        let e = entries.get_object(n);
        let plain = decrypt(&key, n, &e.try_get_string("nonce").unwrap_or_default(), &e.try_get_string("ciphertext").unwrap_or_default())?;
        let s = String::from_utf8(plain.to_vec()).map_err(|_| format!("The secret {} isn't text.", n))?;
        out.insert(n.clone(), s);
    }
    Ok(out)
}

// ---- the engine hook (00-COMMON section 9) ----

/// The values of the named secrets on this instance, for the engine (and
/// the MCP client's server auth). Not a command: values never leave the
/// instance through a reply. Errors are sentences without values.
pub fn resolve(names: &[String]) -> Result<HashMap<String, String>, String> {
    if names.is_empty() {
        return Ok(HashMap::new());
    }
    let _g = lock();
    resolve_in(&root_dir()?, &os_keychain(), names)
}

/// Stores a secret on this instance (the MCP sign-in keeps its tokens here).
pub fn store(name: &str, kind: &str, value: &str, note: &str, by: &str) -> Result<DataObject, String> {
    let _g = lock();
    set_in(&root_dir()?, &os_keychain(), &wanted_store(), name, kind, value, note, by)
}

/// Removes a secret on this instance (MCP sign-in tokens when a server is
/// removed). Ok(false) when there was none.
pub fn forget(name: &str) -> Result<bool, String> {
    let _g = lock();
    delete_in(&root_dir()?, &os_keychain(), name)
}

/// True if this instance's vault has a secret by that name.
pub fn exists(name: &str) -> bool {
    exists_in(&root(), name)
}

// ---- where secrets are used ----

/// The secret names `{{secret:name}}` templates in a text refer to.
pub fn secret_refs(s: &str, out: &mut Vec<String>) {
    let mut rest = s;
    while let Some(a) = rest.find("{{") {
        let after = &rest[a + 2..];
        match after.find("}}") {
            Some(b) => {
                let inner = after[..b].trim();
                if let Some(n) = inner.strip_prefix("secret:") {
                    let n = n.trim().to_string();
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
                rest = &after[b + 2..];
            }
            None => break,
        }
    }
}

/// Every secret reference in a value: strings, and inside objects/arrays.
pub fn secret_refs_in(d: &Data, out: &mut Vec<String>) {
    match d {
        Data::DString(s) => secret_refs(s, out),
        Data::DObject(_) => {
            let o = d.object();
            for (_, v) in o.objects() {
                secret_refs_in(&v, out);
            }
        }
        Data::DArray(_) => {
            for v in d.array().objects() {
                secret_refs_in(&v, out);
            }
        }
        _ => {}
    }
}

fn push_use(map: &mut HashMap<String, Vec<DataObject>>, secret: &str, o: DataObject) {
    map.entry(secret.to_string()).or_default().push(o);
}

/// Who uses each secret: automation steps ({automation, name, step}) and
/// MCP servers ({server, name, field}), keyed by secret name.
pub fn usage_of(automations: &[DataObject], servers: &DataObject) -> HashMap<String, Vec<DataObject>> {
    let mut map: HashMap<String, Vec<DataObject>> = HashMap::new();
    for a in automations {
        let aid = a.try_get_string("id").unwrap_or_default();
        let aname = a.try_get_string("name").unwrap_or_default();
        let steps = a.try_get_array("steps").unwrap_or_else(|_| DataArray::new());
        for s in steps.objects() {
            if !matches!(s, Data::DObject(_)) {
                continue;
            }
            let s = s.object();
            let mut refs = Vec::new();
            secret_refs_in(&Data::DObject(s.data_ref), &mut refs);
            for n in refs {
                let mut o = DataObject::new();
                o.put_string("automation", &aid);
                o.put_string("name", &aname);
                o.put_string("step", &s.try_get_string("id").unwrap_or_default());
                push_use(&mut map, &n, o);
            }
        }
        // A trigger can't hold secrets today, but scan it so one never hides.
        if let Ok(t) = a.try_get_object("trigger") {
            let mut refs = Vec::new();
            secret_refs_in(&Data::DObject(t.data_ref), &mut refs);
            for n in refs {
                let mut o = DataObject::new();
                o.put_string("automation", &aid);
                o.put_string("name", &aname);
                o.put_string("step", "trigger");
                push_use(&mut map, &n, o);
            }
        }
    }
    for (sid, s) in servers.objects() {
        if !matches!(s, Data::DObject(_)) {
            continue;
        }
        let s = s.object();
        let sname = s.try_get_string("name").unwrap_or_default();
        let mut add = |secret: String, field: String| {
            let mut o = DataObject::new();
            o.put_string("server", &sid);
            o.put_string("name", &sname);
            o.put_string("field", &field);
            push_use(&mut map, &secret, o);
        };
        if let Ok(auth) = s.try_get_object("auth") {
            for k in ["secret", "refresh_secret"] {
                let n = auth.try_get_string(k).unwrap_or_default();
                if !n.is_empty() {
                    add(n, format!("auth.{}", k));
                }
            }
        }
        if let Ok(env) = s.try_get_object("env") {
            for (k, v) in env.objects() {
                if let Data::DString(n) = v {
                    if !n.is_empty() {
                        add(n, format!("env.{}", k));
                    }
                }
            }
        }
    }
    map
}

/// The MCP server definitions on this instance (an empty object if none).
pub fn mcp_servers_file() -> DataObject {
    let p = root().join("mcp").join("servers.json");
    if p.is_file() {
        read_json(&p).unwrap_or_else(|e| {
            eprintln!("automations.vault: {}", e);
            DataObject::new()
        })
    } else {
        DataObject::new()
    }
}

/// Who uses each secret on this instance.
pub fn usage() -> HashMap<String, Vec<DataObject>> {
    usage_of(&all_automations(), &mcp_servers_file())
}

pub fn uses_array(v: Option<&Vec<DataObject>>) -> DataArray {
    let mut a = DataArray::new();
    if let Some(v) = v {
        for o in v {
            a.push_object(o.clone());
        }
    }
    a
}

/// A FLAT success reply: the object with status ok.
pub fn flat_ok(mut o: DataObject) -> DataObject {
    o.put_string("status", "ok");
    o
}

/// Wipes a String's bytes (best effort: copies made elsewhere stay).
pub fn wipe(mut s: String) {
    s.zeroize();
}

/// A temp folder for tests, removed by the caller.
pub fn test_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("au-vault-{}-{}-{}", tag, std::process::id(), rand_hex()));
    let _ = std::fs::create_dir_all(&d);
    d
}

/// A keychain in memory, or one that always fails (for tests).
pub struct FakeKeychain {
    pub keys: Mutex<HashMap<String, Vec<u8>>>,
    pub broken: Mutex<Option<String>>,
}

impl FakeKeychain {
    pub fn new() -> Self {
        FakeKeychain { keys: Mutex::new(HashMap::new()), broken: Mutex::new(None) }
    }
    pub fn broken(why: &str) -> Self {
        FakeKeychain { keys: Mutex::new(HashMap::new()), broken: Mutex::new(Some(why.to_string())) }
    }
    pub fn break_it(&self, why: &str) {
        *self.broken.lock().unwrap() = Some(why.to_string());
    }
}

impl Keychain for FakeKeychain {
    fn get(&self, account: &str) -> Result<Option<Vec<u8>>, String> {
        if let Some(w) = self.broken.lock().unwrap().clone() {
            return Err(w);
        }
        Ok(self.keys.lock().unwrap().get(account).cloned())
    }
    fn set(&self, account: &str, key: &[u8]) -> Result<(), String> {
        if let Some(w) = self.broken.lock().unwrap().clone() {
            return Err(w);
        }
        self.keys.lock().unwrap().insert(account.to_string(), key.to_vec());
        Ok(())
    }
}

/// The checks test_vault runs (and the unit tests below): (check, passed).
/// Everything happens in a temp folder with a fake keychain; the instance's
/// vault and the OS keychain are never touched.
pub fn self_checks() -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut check = |name: &str, ok: bool| out.push((name.to_string(), ok));
    let value = format!("v-{}", rand_hex());

    // file store, roundtrip, no plaintext on disk
    let d = test_dir("file");
    let kc = FakeKeychain::broken("no keychain here");
    let set = set_in(&d, &kc, "", "api_token", "token", &value, "a note", "admin");
    check("set stores a secret with the file key store when there is no keychain", set.as_ref().map(|o| o.try_get_string("key_store").unwrap_or_default() == "file").unwrap_or(false));
    check("set's reply holds no value", set.as_ref().map(|o| !o.to_string().contains(&value)).unwrap_or(false));
    let disk = std::fs::read_to_string(d.join(VAULT_FILE)).unwrap_or_default();
    check("vault.json holds no plaintext", !disk.is_empty() && !disk.contains(&value));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let m = |f: &str| std::fs::metadata(d.join(f)).map(|m| m.permissions().mode() & 0o777).unwrap_or(0);
        check("vault.key and vault.json are mode 600", m(KEY_FILE) == 0o600 && m(VAULT_FILE) == 0o600);
    }
    let r = resolve_in(&d, &kc, &["api_token".to_string()]);
    check("resolve gives the value back", r.as_ref().map(|m| m.get("api_token") == Some(&value)).unwrap_or(false));
    check("resolve refuses an unknown name", resolve_in(&d, &kc, &["nope".to_string()]).is_err());

    // a ciphertext moved to another name doesn't decrypt
    if let Ok(Some(mut v)) = load_vault(&d) {
        let mut entries = entries_of(&v);
        let e = entries.get_object("api_token").deep_copy();
        entries.put_object("other_name", e);
        v.put_object("entries", entries);
        let _ = save_vault(&d, &v);
    }
    let moved = resolve_in(&d, &kc, &["other_name".to_string()]);
    check("a ciphertext copied under another name fails to decrypt", matches!(&moved, Err(e) if e.contains("can't be decrypted")));

    // names and values
    check("bad names are refused", ["", "UPPER", "a-b", "a b", "../x", &"a".repeat(49)].iter().all(|n| set_in(&d, &kc, "", n, "token", &value, "", "admin").is_err()));
    check("a 48-character name is fine", set_in(&d, &kc, "", &"a".repeat(48), "token", &value, "", "admin").is_ok());
    check("values under 4 bytes are refused", set_in(&d, &kc, "", "short", "token", "abc", "", "admin").is_err());
    check("values over 64 KB are refused", set_in(&d, &kc, "", "long", "token", &"x".repeat(MAX_VALUE + 1), "", "admin").is_err());
    check("unknown kinds are refused", set_in(&d, &kc, "", "kindy", "magic", &value, "", "admin").is_err());

    // a lost key file fails every call and makes no new key
    let _ = std::fs::remove_file(d.join(KEY_FILE));
    let l = list_in(&d, &kc);
    let s2 = set_in(&d, &kc, "", "another", "token", &value, "", "admin");
    let r2 = resolve_in(&d, &kc, &["api_token".to_string()]);
    let del = delete_in(&d, &kc, "api_token");
    check("a lost key file fails list, set, resolve and delete with the sentence", [l.err(), s2.err(), r2.err(), del.err()].iter().all(|e| e.as_deref().map(|m| m.contains("won't make a new key")).unwrap_or(false)));
    check("no new key file is made", !d.join(KEY_FILE).exists());
    let _ = std::fs::remove_dir_all(&d);

    // keychain store, then the keychain goes away
    let d = test_dir("kc");
    let kc = FakeKeychain::new();
    let set = set_in(&d, &kc, "", "gh", "token", &value, "", "admin");
    check("with a working keychain the key goes there and not in vault.key", set.as_ref().map(|o| o.try_get_string("key_store").unwrap_or_default() == "keychain").unwrap_or(false) && !d.join(KEY_FILE).exists());
    check("resolve works with the keychain key", resolve_in(&d, &kc, &["gh".to_string()]).map(|m| m.get("gh") == Some(&value)).unwrap_or(false));
    kc.break_it("locked");
    let l = list_in(&d, &kc);
    check("a keychain that can't be read fails with the sentence, no switch to a file", matches!(&l, Err(e) if e.contains("keychain")) && !d.join(KEY_FILE).exists());
    let _ = std::fs::remove_dir_all(&d);

    // references
    let mut refs = Vec::new();
    secret_refs("Bearer {{secret:gh}} and {{ secret: pg }} and {{steps.s1.ok}} {{secret:gh}}", &mut refs);
    check("secret references are found once each, with or without spaces", refs == vec!["gh".to_string(), "pg".to_string()]);
    let a = DataObject::from_string(r#"{"id":"a1","name":"Backup","steps":[{"id":"s1","kind":"script","params":{"env":{"PGPASSWORD":"{{secret:pg}}"}}},{"id":"s2","kind":"http","params":{"headers":["x {{secret:gh}}"]}}]}"#);
    let srv = DataObject::from_string(r#"{"m1":{"name":"GitHub","auth":{"kind":"bearer","secret":"gh"},"env":{"TOKEN":"pg"}}}"#);
    let u = usage_of(&[a], &srv);
    check("used_by finds automation steps and MCP servers", u.get("pg").map(|v| v.len()) == Some(2) && u.get("gh").map(|v| v.len()) == Some(2));
    wipe(value);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }

    #[test]
    fn self_checks_pass() {
        init();
        for (name, ok) in self_checks() {
            assert!(ok, "{}", name);
        }
    }

    #[test]
    fn encrypt_binds_the_name() {
        let k = [7u8; 32];
        let (n, c) = encrypt(&k, "one", b"value-1").unwrap();
        assert_eq!(&decrypt(&k, "one", &n, &c).unwrap()[..], b"value-1");
        assert!(decrypt(&k, "two", &n, &c).is_err());
        assert!(decrypt(&[8u8; 32], "one", &n, &c).is_err());
    }

    #[test]
    fn names() {
        assert!(valid_name("github_token_2"));
        for bad in ["", "A", "a.b", "a/b", "é", "a\n"] {
            assert!(!valid_name(bad), "{:?}", bad);
        }
    }

    /// The real OS keychain with a throwaway entry, removed afterwards.
    /// Run by hand: cargo test --release --features=serde_support -- --ignored os_keychain
    #[test]
    #[ignore]
    fn os_keychain_roundtrip() {
        let account = format!("throwaway-test-{}", rand_hex());
        let kc = OsKeychain { service: "newbound-automations-test".to_string() };
        let key = [42u8; 32];
        if let Err(e) = kc.set(&account, &key) {
            eprintln!("no usable OS keychain here: {}", e);
            return;
        }
        let back = kc.get(&account);
        let _ = keyring::Entry::new("newbound-automations-test", &account).and_then(|e| e.delete_credential());
        assert_eq!(back.unwrap().unwrap(), key.to_vec());
        assert_eq!(kc.get(&account).unwrap(), None, "the throwaway entry was removed");
    }
}

pub fn execute(_: DataObject) -> DataObject {
    use std::panic;
    let ax = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        core()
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

pub fn core() -> DataObject {
let _g = lock();
let dir = root();
let mut o = DataObject::new();
match key_store_of(&dir) {
    Ok(ks) => o.put_string("key_store", &ks),
    Err(e) => return reply_err(&e),
}
let count = match std::fs::read_to_string(dir.join("vault.json")) {
    Ok(s) => DataObject::try_from_string(&s).ok()
        .and_then(|v| v.try_get_object("entries").ok())
        .map(|e| e.get_keys().len()).unwrap_or(0),
    Err(_) => 0,
};
o.put_int("count", count as i64);
flat_ok(o)

}
