use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

// automations.scripts: run a local program or script on this machine
// (2-SCRIPTS S1-S4). The planning is in pure functions (plan,
// default_shell, script_extension, line_endings, missing_shell_message,
// path_candidates, mask, Captured) so every OS is tested on any OS; the
// runner below them spawns, drains, times out and kills the process tree.
//
// API for the engine (also documented in 00-COMMON section 9):
//   run_script(&params) -> DataObject   same params and reply as the command;
//                                       absent keys are fine
//   cancel_step(run_id, step_id) -> bool   kill that step's process tree
//   cancel_run(run_id) -> usize            every running step of a run
//   reap_leftovers() -> Vec<Leftover>      at boot: stop what a stopped
//                                          Newbound left running

/// Every value `shell` accepts.
pub const SHELLS: [&str; 9] = ["none", "default", "sh", "bash", "zsh", "pwsh", "powershell", "cmd", "python"];
/// Real shells, in the order `shells` lists them.
pub const SHELL_PROGRAMS: [&str; 7] = ["sh", "bash", "zsh", "pwsh", "powershell", "cmd", "python"];
pub const DEFAULT_TIMEOUT_SECS: u64 = 300;
pub const MAX_TIMEOUT_SECS: u64 = 86_400;
/// Kept per stream: the first and the last KEEP bytes.
pub const KEEP: usize = 512 * 1024;
/// Bytes of recent output sent with each step_output event.
pub const TAIL: usize = 2048;
/// Grace between SIGTERM and SIGKILL.
pub const GRACE: Duration = Duration::from_secs(5);
/// How long the pipes may stay open after the process tree is gone.
pub const DRAIN_WAIT: Duration = Duration::from_secs(5);
pub const MASK: &str = "••••";

// ---------------------------------------------------------------- planning

/// The shell `default` means on an OS, given the shells found there.
pub fn default_shell(os: &str, available: &[&str]) -> String {
    if os == "windows" {
        if available.contains(&"powershell") || !available.contains(&"pwsh") {
            return "powershell".to_string();
        }
        return "pwsh".to_string();
    }
    "sh".to_string()
}

/// The script file's extension for a shell ("" for none).
pub fn script_extension(shell: &str) -> &'static str {
    match shell {
        "sh" | "bash" | "zsh" => "sh",
        "pwsh" | "powershell" => "ps1",
        "cmd" => "cmd",
        "python" => "py",
        _ => "",
    }
}

/// The line ending a shell's script file is written with.
pub fn line_endings(shell: &str) -> &'static str {
    if shell == "cmd" { "\r\n" } else { "\n" }
}

/// The script as written to its file: line endings made the shell's own,
/// and a UTF-8 byte order mark for PowerShell (Windows PowerShell 5.1 reads
/// a file without one in the ANSI code page, which garbles non-ASCII text).
pub fn script_bytes(shell: &str, script: &str) -> Vec<u8> {
    let lf = script.replace("\r\n", "\n");
    let text = if line_endings(shell) == "\r\n" { lf.replace('\n', "\r\n") } else { lf };
    let mut out = Vec::new();
    if script_extension(shell) == "ps1" {
        out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    out.extend_from_slice(text.as_bytes());
    out
}

/// The program names to look for on PATH for a shell, in order.
pub fn program_names(shell: &str) -> Vec<&'static str> {
    match shell {
        "sh" => vec!["sh"],
        "bash" => vec!["bash"],
        "zsh" => vec!["zsh"],
        "pwsh" => vec!["pwsh"],
        "powershell" => vec!["powershell"],
        "cmd" => vec!["cmd"],
        "python" => vec!["python3", "python"],
        _ => vec![],
    }
}

/// The exact program and arguments for a run. `shell` is a real shell or
/// `none` (never `default`: resolve that first). The program is the first
/// of program_names(shell); the runner swaps in the path found on PATH.
pub fn plan(os: &str, shell: &str, script_path: &str, argv: &[String]) -> Result<Vec<String>, String> {
    let file = script_path.to_string();
    let v = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
    match shell {
        "none" => {
            if argv.is_empty() || argv[0].trim().is_empty() {
                return Err("argv is empty: give the program, then its arguments, e.g. [\"ls\", \"-la\"].".to_string());
            }
            Ok(argv.to_vec())
        }
        "sh" | "bash" | "zsh" => Ok(vec![shell.to_string(), file]),
        "pwsh" | "powershell" => {
            let mut a = v(&[shell, "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]);
            a.push(file);
            Ok(a)
        }
        "cmd" => {
            if os != "windows" {
                return Err(format!("cmd only exists on Windows; this machine runs {}. Use sh.", os_label(os, false, false)));
            }
            let mut a = v(&["cmd", "/d", "/c"]);
            a.push(file);
            Ok(a)
        }
        "python" => Ok(vec!["python3".to_string(), "-I".to_string(), file]),
        "default" => Err("Resolve the default shell before planning.".to_string()),
        other => Err(format!("'{}' isn't a shell this runner knows. Use one of: {}.", other, SHELLS.join(", "))),
    }
}

/// A person's name for an OS.
pub fn os_label(os: &str, nixos: bool, pi: bool) -> String {
    match os {
        "linux" if nixos => "NixOS".to_string(),
        "linux" if pi => "Linux on a Raspberry Pi".to_string(),
        "linux" => "Linux".to_string(),
        "macos" => "macOS".to_string(),
        "windows" => "Windows".to_string(),
        "freebsd" => "FreeBSD".to_string(),
        other => other.to_string(),
    }
}

/// The sentence for a shell that isn't on this machine.
pub fn missing_shell_message(machine: &str, os: &str, shell: &str) -> String {
    let fallback = if os.starts_with("Windows") { "powershell" } else { "sh" };
    match shell {
        "python" => format!("Python isn't installed on {} ({}): neither python3 nor python is on PATH. Install Python, or use {}.", machine, os, fallback),
        "powershell" if !os.starts_with("Windows") => format!("powershell (Windows PowerShell) isn't installed on {} ({}). Use pwsh (PowerShell 7) or sh.", machine, os),
        "cmd" => format!("cmd isn't available on {} ({}). Use {}.", machine, os, fallback),
        "sh" => format!("sh isn't on PATH on {} ({}). Check the PATH Newbound runs with.", machine, os),
        _ => format!("{} isn't installed on {} ({}). Use {}, or install {}.", shell, machine, os, fallback, shell),
    }
}

/// Where to look for `name` on a PATH, in order. Windows splits on `;`
/// and tries each PATHEXT extension (and the bare name if it has one).
pub fn path_candidates(name: &str, path_var: &str, os: &str, pathext: &str) -> Vec<String> {
    let (split, sep) = if os == "windows" { (';', "\\") } else { (':', "/") };
    let exts: Vec<String> = if os == "windows" {
        let pe = if pathext.trim().is_empty() { ".COM;.EXE;.BAT;.CMD" } else { pathext };
        pe.split(';').filter(|e| !e.is_empty()).map(|e| e.to_lowercase()).collect()
    } else {
        vec![]
    };
    let has_ext = os == "windows" && exts.iter().any(|e| name.to_lowercase().ends_with(e.as_str()));
    let mut out = Vec::new();
    for dir in path_var.split(split) {
        let dir = dir.trim().trim_matches('"');
        if dir.is_empty() {
            continue;
        }
        let base = if dir.ends_with(sep) || dir.ends_with('/') { format!("{}{}", dir, name) } else { format!("{}{}{}", dir, sep, name) };
        if os == "windows" {
            if has_ext {
                out.push(base.clone());
            }
            for e in &exts {
                out.push(format!("{}{}", base, e));
            }
        } else {
            out.push(base);
        }
    }
    out
}

/// The first candidate that is an executable file.
pub fn find_program(name: &str, path_var: &str) -> Option<PathBuf> {
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    for c in path_candidates(name, path_var, std::env::consts::OS, &pathext) {
        let p = PathBuf::from(&c);
        if is_executable(&p) {
            return Some(p);
        }
    }
    None
}

fn is_executable(p: &Path) -> bool {
    match std::fs::metadata(p) {
        Ok(m) if m.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                m.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                true
            }
        }
        _ => false,
    }
}

/// The first program of a shell found on PATH (python: python3, then python).
pub fn find_shell(shell: &str, path_var: &str) -> Option<PathBuf> {
    for n in program_names(shell) {
        if let Some(p) = find_program(n, path_var) {
            return Some(p);
        }
    }
    if shell == "cmd" && std::env::consts::OS == "windows" {
        if let Ok(c) = std::env::var("ComSpec") {
            let p = PathBuf::from(c);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

// ---------------------------------------------------------------- machine

fn command_line_first(program: &str, args: &[&str]) -> Option<String> {
    let path = std::env::var("PATH").unwrap_or_default();
    let prog = find_program(program, &path)?;
    let spec = Spec::quick(prog, args.iter().map(|s| s.to_string()).collect(), Duration::from_secs(2));
    let out = spawn_and_wait(spec).ok()?;
    let mut text = out.stdout.clone();
    if text.trim().is_empty() {
        text = out.stderr.clone();
    }
    text.lines().map(|l| l.trim()).find(|l| !l.is_empty()).map(|l| l.chars().take(200).collect())
}

/// This machine's name, for sentences.
pub fn machine_name() -> String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        for k in ["COMPUTERNAME", "HOSTNAME"] {
            if let Ok(v) = std::env::var(k) {
                if !v.trim().is_empty() {
                    return v.trim().to_string();
                }
            }
        }
        if let Ok(v) = std::fs::read_to_string("/etc/hostname") {
            if !v.trim().is_empty() {
                return v.trim().to_string();
            }
        }
        command_line_first("hostname", &[]).unwrap_or_else(|| "this machine".to_string())
    })
    .clone()
}

/// This machine's OS, for sentences (NixOS and the Pi are named).
pub fn this_os_label() -> String {
    let os = std::env::consts::OS;
    let nixos = os == "linux" && Path::new("/etc/NIXOS").exists();
    let pi = os == "linux"
        && std::fs::read_to_string("/proc/device-tree/model").map(|m| m.contains("Raspberry Pi")).unwrap_or(false);
    os_label(os, nixos, pi)
}

/// True when Newbound runs as root (Unix, effective uid 0).
pub fn as_root() -> bool {
    #[cfg(unix)]
    {
        extern "C" {
            fn geteuid() -> u32;
        }
        unsafe { geteuid() == 0 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

// ---------------------------------------------------------------- redaction

fn b64(input: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        let chars = chunk.len() + 1;
        for i in 0..4 {
            if i < chars {
                out.push(alphabet[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else if pad {
                out.push('=');
            }
        }
    }
    out
}

pub fn base64_std(s: &str) -> String {
    b64(s.as_bytes(), b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", true)
}

pub fn base64_url(s: &str) -> String {
    b64(s.as_bytes(), b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_", false)
}

/// Percent-encoding of everything but the unreserved characters.
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// `text` with every secret (and its base64 and URL-encoded forms) replaced
/// by ••••(name), or a bare •••• for a secret given without a name. The
/// masking itself is the engine's redaction
/// (crate::automations::engine::check::redact).
pub fn mask(text: &str, secrets: &[(String, String)]) -> String {
    crate::automations::engine::check::redact(text, secrets)
}

/// Secret values without names (they mask as a bare ••••).
pub fn unnamed(values: &[String]) -> Vec<(String, String)> {
    values.iter().map(|v| (String::new(), v.clone())).collect()
}

/// Masks a stream that arrives in chunks: holds back the last
/// (longest needle - 1) bytes so a secret split across two chunks is still
/// caught.
pub struct Masker {
    needles: Vec<(Vec<u8>, Vec<u8>)>,
    hold: usize,
    pending: Vec<u8>,
}

impl Masker {
    pub fn new(secrets: &[(String, String)]) -> Masker {
        let needles = crate::automations::engine::check::redaction_needles(secrets);
        let hold = needles.iter().map(|n| n.0.len()).max().unwrap_or(1).saturating_sub(1);
        Masker { needles, hold, pending: Vec::new() }
    }

    pub fn push(&mut self, chunk: &[u8]) -> Vec<u8> {
        if self.needles.is_empty() {
            return chunk.to_vec();
        }
        self.pending.extend_from_slice(chunk);
        let masked = crate::automations::engine::check::redact_bytes(&self.pending, &self.needles);
        let cut = masked.len().saturating_sub(self.hold);
        self.pending = masked[cut..].to_vec();
        masked[..cut].to_vec()
    }

    pub fn finish(&mut self) -> Vec<u8> {
        let rest = std::mem::take(&mut self.pending);
        if self.needles.is_empty() { rest } else { crate::automations::engine::check::redact_bytes(&rest, &self.needles) }
    }
}

// ---------------------------------------------------------------- output

/// One output stream: the first KEEP bytes, the last KEEP bytes, and the
/// total.
#[derive(Default)]
pub struct Captured {
    head: Vec<u8>,
    tail: Vec<u8>,
    pub total: u64,
    keep: usize,
}

impl Captured {
    pub fn new(keep: usize) -> Captured {
        Captured { head: Vec::new(), tail: Vec::new(), total: 0, keep }
    }

    pub fn push(&mut self, b: &[u8]) {
        self.total += b.len() as u64;
        let room = self.keep.saturating_sub(self.head.len()).min(b.len());
        self.head.extend_from_slice(&b[..room]);
        self.tail.extend_from_slice(&b[room..]);
        if self.tail.len() > 2 * self.keep.max(1) {
            let drop = self.tail.len() - self.keep;
            self.tail.drain(..drop);
        }
    }

    /// The text kept, with "… N bytes cut …" where the middle was dropped.
    pub fn text(&self) -> String {
        let tail = if self.tail.len() > self.keep { &self.tail[self.tail.len() - self.keep..] } else { &self.tail[..] };
        let cut = self.total - self.head.len() as u64 - tail.len() as u64;
        let mut out = String::from_utf8_lossy(&self.head).to_string();
        if cut > 0 {
            out.push_str(&format!("\n… {} bytes cut …\n", cut));
        }
        out.push_str(&String::from_utf8_lossy(tail));
        out
    }
}

/// Prefix of every stderr line in a step's .log.
pub const STDERR_PREFIX: &str = "[stderr] ";
/// A line longer than this goes to the .log in pieces, each ending a log line.
pub const LOG_LINE_MAX: usize = 64 * 1024;

/// Turns two streams that arrive in arbitrary pieces into whole log
/// lines: each stream's bytes wait until their newline, so the two never
/// mix inside a line. Stderr lines start with STDERR_PREFIX. A line longer
/// than LOG_LINE_MAX, and an unfinished last line, are ended with a
/// newline of their own.
#[derive(Default)]
pub struct LogLines {
    out: Vec<u8>,
    err: Vec<u8>,
}

impl LogLines {
    fn emit(is_err: bool, line: &[u8], to: &mut Vec<u8>) {
        if is_err {
            to.extend_from_slice(STDERR_PREFIX.as_bytes());
        }
        to.extend_from_slice(line);
        if line.last() != Some(&b'\n') {
            to.push(b'\n');
        }
    }

    /// Bytes from one stream; returns the whole lines ready for the log.
    pub fn push(&mut self, is_err: bool, b: &[u8]) -> Vec<u8> {
        let buf = if is_err { &mut self.err } else { &mut self.out };
        buf.extend_from_slice(b);
        let mut ready = Vec::new();
        loop {
            match buf.iter().position(|c| *c == b'\n') {
                Some(p) if p < LOG_LINE_MAX => {
                    let line: Vec<u8> = buf.drain(..=p).collect();
                    LogLines::emit(is_err, &line, &mut ready);
                }
                _ if buf.len() >= LOG_LINE_MAX => {
                    let part: Vec<u8> = buf.drain(..LOG_LINE_MAX).collect();
                    LogLines::emit(is_err, &part, &mut ready);
                }
                _ => break,
            }
        }
        ready
    }

    /// The unfinished lines as they would be ended now, stdout first,
    /// without taking them (for the live tail).
    pub fn pending(&self) -> Vec<u8> {
        let mut ready = Vec::new();
        for (is_err, buf) in [(false, &self.out), (true, &self.err)] {
            if !buf.is_empty() {
                LogLines::emit(is_err, buf, &mut ready);
            }
        }
        ready
    }

    /// The unfinished last lines, stdout first.
    pub fn finish(&mut self) -> Vec<u8> {
        let mut ready = Vec::new();
        for is_err in [false, true] {
            let buf = std::mem::take(if is_err { &mut self.err } else { &mut self.out });
            if !buf.is_empty() {
                LogLines::emit(is_err, &buf, &mut ready);
            }
        }
        ready
    }
}

struct Shared {
    out: Captured,
    err: Captured,
    recent: Vec<u8>,
    log: Option<std::fs::File>,
    lines: LogLines,
    closed: bool,
}

impl Shared {
    fn take(&mut self, is_err: bool, b: &[u8]) {
        if self.closed || b.is_empty() {
            return;
        }
        if is_err { self.err.push(b) } else { self.out.push(b) }
        let ready = self.lines.push(is_err, b);
        self.lines_out(&ready);
    }

    /// Whole lines: to the live tail, and to the .log if there is one.
    fn lines_out(&mut self, ready: &[u8]) {
        if ready.is_empty() {
            return;
        }
        self.recent.extend_from_slice(ready);
        if self.recent.len() > 4 * TAIL {
            let drop = self.recent.len() - 2 * TAIL;
            self.recent.drain(..drop);
        }
        if let Some(f) = self.log.as_mut() {
            let _ = f.write_all(ready);
        }
    }

    /// The last TAIL bytes of output for a step_output event: whole lines
    /// (stderr ones prefixed), then each stream's unfinished line. Starts
    /// at a line start when it had to be cut.
    fn tail(&self) -> String {
        let mut all = self.recent.clone();
        all.extend(self.lines.pending());
        tail_text(&all, TAIL)
    }
}

/// The last `max` bytes of `all`, starting after a newline when cut.
pub fn tail_text(all: &[u8], max: usize) -> String {
    if all.len() <= max {
        return String::from_utf8_lossy(all).to_string();
    }
    let cut = &all[all.len() - max..];
    let start = cut.iter().position(|c| *c == b'\n').map(|p| p + 1).unwrap_or(0);
    String::from_utf8_lossy(&cut[start..]).to_string()
}

// ---------------------------------------------------------------- cancel registry

/// A running step that can be cancelled.
pub struct Running {
    cancel: AtomicBool,
}

fn registry() -> &'static Mutex<HashMap<String, Arc<Running>>> {
    static R: OnceLock<Mutex<HashMap<String, Arc<Running>>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(HashMap::new()))
}

fn reg_key(run_id: &str, step_id: &str) -> String {
    format!("{}/{}", run_id, step_id)
}

/// Asks the runner to kill a step's process tree. True if it was running.
pub fn cancel_step(run_id: &str, step_id: &str) -> bool {
    let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
    match reg.get(&reg_key(run_id, step_id)) {
        Some(r) => {
            r.cancel.store(true, Ordering::SeqCst);
            true
        }
        None => false,
    }
}

/// Cancels every running step of a run. Returns how many.
pub fn cancel_run(run_id: &str) -> usize {
    let prefix = format!("{}/", run_id);
    let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
    let mut n = 0;
    for (k, r) in reg.iter() {
        if k.starts_with(&prefix) {
            r.cancel.store(true, Ordering::SeqCst);
            n += 1;
        }
    }
    n
}

struct RegGuard(Option<String>);

impl Drop for RegGuard {
    fn drop(&mut self) {
        if let Some(k) = &self.0 {
            registry().lock().unwrap_or_else(|e| e.into_inner()).remove(k);
        }
    }
}

// ---------------------------------------------------------------- leftovers

// A script whose Newbound stops keeps running on Unix (it is in its own
// process group, so nothing kills it with the server). Each spawn records
// how to find it again in runtime/automations/procs/<id>.json, written
// atomically and deleted when the step ends. At the next start
// reap_leftovers() stops what a record names, but only after proving the
// process is still the one that was started: its command line must still
// name the run's own temp script (or the program) and it must have started
// when the record says, so a reused pid is never touched. On Windows each
// step's processes are in a job object that ends them when Newbound's
// handle to it closes, which the OS does when Newbound exits for any
// reason, so there the records only tell the step what happened.

/// What reap_leftovers() did about one record.
pub struct Leftover {
    pub run_id: String,
    pub step_id: String,
    pub pid: u32,
    /// stopped | ended | unverified
    pub outcome: String,
}

impl Leftover {
    /// What the step's record says about its processes.
    pub fn sentence(&self) -> String {
        match self.outcome.as_str() {
            "stopped" => "Newbound stopped during this step; the processes it left running were stopped when Newbound started again.".to_string(),
            "unverified" => format!("Newbound stopped during this step. Process group {} is still running but could not be confirmed as this step's, so it was left alone.", self.pid),
            _ => "Newbound stopped during this step; its processes ended with it.".to_string(),
        }
    }
}

/// Deletes the record when the step ends, however it ends.
struct ProcRecord(Option<PathBuf>);

impl Drop for ProcRecord {
    fn drop(&mut self) {
        if let Some(p) = &self.0 {
            let _ = std::fs::remove_file(p);
        }
    }
}

fn write_proc_record(pid: u32, marker: &str, key: &Option<(String, String)>, started: i64) -> ProcRecord {
    let dir = match sub_dir(&["procs"]) {
        Ok(d) => d,
        Err(_) => return ProcRecord(None),
    };
    let mut o = DataObject::new();
    o.put_int("pid", pid as i64);
    o.put_string("marker", marker);
    o.put_int("started", started);
    o.put_int("server_pid", std::process::id() as i64);
    o.put_string("os", std::env::consts::OS);
    let (r, s) = key.clone().unwrap_or_default();
    o.put_string("run_id", &r);
    o.put_string("step_id", &s);
    let path = dir.join(format!("{}.json", new_id()));
    match write_atomic(&path, o.to_string().as_bytes()) {
        Ok(()) => {
            set_owner_only(&path);
            ProcRecord(Some(path))
        }
        Err(_) => ProcRecord(None),
    }
}

/// `ps` elapsed time ([[dd-]hh:]mm:ss) in seconds.
pub fn parse_etime(s: &str) -> Option<u64> {
    let (days, rest) = match s.split_once('-') {
        Some((d, r)) => (d.parse::<u64>().ok()?, r),
        None => (0, s),
    };
    let mut secs = 0u64;
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    for p in parts {
        secs = secs * 60 + p.parse::<u64>().ok()?;
    }
    Some(days * 86_400 + secs)
}

/// What `ps -o etime= -o args=` printed for a process: Some((elapsed, args)),
/// None when no such process. Err when ps itself could not be run.
pub fn parse_ps_line(out: &str) -> Option<(u64, String)> {
    let line = out.lines().map(|l| l.trim()).find(|l| !l.is_empty())?;
    let (et, args) = match line.split_once(char::is_whitespace) {
        Some((e, a)) => (e, a.trim()),
        None => (line, ""),
    };
    Some((parse_etime(et)?, args.to_string()))
}

/// True when a process (elapsed seconds, command line) is the one a record
/// describes: it names the marker and started within 3 s of `started`.
pub fn is_same_process(etime: u64, args: &str, marker: &str, started_ms: i64, now: i64) -> bool {
    if marker.is_empty() || !args.contains(marker) {
        return false;
    }
    let began = now / 1000 - etime as i64;
    (began - started_ms / 1000).abs() <= 3
}

#[cfg(unix)]
fn ps_of(pid: u32) -> Result<Option<(u64, String)>, String> {
    // POSIX ps (procps on Linux and the Pi, BSD ps on macOS); -ww: never cut
    // the command line at a terminal width.
    let out = Command::new("ps")
        .args(["-ww", "-o", "etime=", "-o", "args=", "-p", &pid.to_string()])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    match parse_ps_line(&text) {
        Some(x) => Ok(Some(x)),
        None if !out.status.success() && text.trim().is_empty() => Ok(None),
        None => Err(format!("unexpected ps output: {}", text.trim())),
    }
}

/// At library start: for every process record a previous Newbound left,
/// stop the process group if it is provably the step's, and delete the
/// record. Records written by this Newbound (a step that already started)
/// are left alone.
pub fn reap_leftovers() -> Vec<Leftover> {
    let mut done = Vec::new();
    let dir = match sub_dir(&["procs"]) {
        Ok(d) => d,
        Err(_) => return done,
    };
    for path in json_files(&dir) {
        let rec = match read_json(&path) {
            Ok(r) => r,
            Err(_) => {
                let _ = std::fs::remove_file(&path);
                continue;
            }
        };
        if rec.try_get_int("server_pid").unwrap_or(0) == std::process::id() as i64 {
            continue;
        }
        let pid = rec.try_get_int("pid").unwrap_or(0);
        let mut left = Leftover {
            run_id: rec.try_get_string("run_id").unwrap_or_default(),
            step_id: rec.try_get_string("step_id").unwrap_or_default(),
            pid: if pid > 1 && pid <= u32::MAX as i64 { pid as u32 } else { 0 },
            outcome: "ended".to_string(),
        };
        #[cfg(unix)]
        {
            if left.pid > 1 && tree::alive(left.pid) {
                let marker = rec.try_get_string("marker").unwrap_or_default();
                let started = rec.try_get_int("started").unwrap_or(0);
                match ps_of(left.pid) {
                    Ok(Some((etime, args))) if is_same_process(etime, &args, &marker, started, now_ms()) => {
                        tree::signal(left.pid, tree::SIGTERM);
                        let until = Instant::now() + GRACE;
                        while Instant::now() < until && tree::alive(left.pid) {
                            std::thread::sleep(Duration::from_millis(50));
                        }
                        if tree::alive(left.pid) {
                            tree::signal(left.pid, tree::SIGKILL);
                        }
                        left.outcome = "stopped".to_string();
                    }
                    // The leader is gone or is another program now: the
                    // group can't be proven to be the step's.
                    Ok(_) => left.outcome = "unverified".to_string(),
                    Err(e) => {
                        eprintln!("automations: could not check process {} with ps: {}", left.pid, e);
                        left.outcome = "unverified".to_string();
                    }
                }
            }
        }
        if left.outcome == "unverified" {
            eprintln!("automations: process group {} from a stopped run may still be running; it could not be confirmed as the step's, so it was left alone", left.pid);
        }
        let _ = std::fs::remove_file(&path);
        done.push(left);
    }
    done
}

// ---------------------------------------------------------------- process tree

#[cfg(unix)]
mod tree {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    pub const SIGTERM: i32 = 15;
    pub const SIGKILL: i32 = 9;

    /// Signals the whole process group (libc kill; the external
    /// `kill -KILL -<pgid>` silently does nothing on procps-ng 4.x).
    pub fn signal(pgid: u32, sig: i32) -> bool {
        unsafe { kill(-(pgid as i32), sig) == 0 }
    }

    pub fn alive(pgid: u32) -> bool {
        signal(pgid, 0)
    }
}

/// The handle that kills a child's whole tree on every OS.
struct Tree {
    #[cfg_attr(windows, allow(dead_code))]
    pid: u32,
    #[cfg(windows)]
    job: windows_sys::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
unsafe impl Send for Tree {}

impl Tree {
    #[cfg(unix)]
    fn attach(child: &Child) -> Tree {
        Tree { pid: child.id() }
    }

    #[cfg(windows)]
    fn attach(child: &Child) -> Tree {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if !job.is_null() {
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                AssignProcessToJobObject(job, child.as_raw_handle() as _);
            }
            Tree { pid: child.id(), job }
        }
    }

    #[cfg(not(any(unix, windows)))]
    fn attach(child: &Child) -> Tree {
        Tree { pid: child.id() }
    }

    /// Stops the tree: SIGTERM to the group, SIGKILL after the grace
    /// period (Unix); terminate the job (Windows). Reaps the child.
    fn kill(&self, child: &mut Child) {
        #[cfg(unix)]
        {
            tree::signal(self.pid, tree::SIGTERM);
            let until = Instant::now() + GRACE;
            while Instant::now() < until {
                if let Ok(Some(_)) = child.try_wait() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            if let Ok(None) = child.try_wait() {
                tree::signal(self.pid, tree::SIGKILL);
            }
            let _ = child.wait();
            self.sweep(until);
        }
        #[cfg(windows)]
        {
            unsafe {
                windows_sys::Win32::System::JobObjects::TerminateJobObject(self.job, 1);
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// After the main process ended: stop whatever it left running in its
    /// group (SIGTERM, then SIGKILL at `until`).
    fn sweep(&self, until: Instant) {
        #[cfg(unix)]
        {
            if !tree::alive(self.pid) {
                return;
            }
            tree::signal(self.pid, tree::SIGTERM);
            while Instant::now() < until && tree::alive(self.pid) {
                std::thread::sleep(Duration::from_millis(20));
            }
            if tree::alive(self.pid) {
                tree::signal(self.pid, tree::SIGKILL);
            }
        }
        #[cfg(windows)]
        {
            let _ = until;
            unsafe {
                windows_sys::Win32::System::JobObjects::TerminateJobObject(self.job, 1);
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = until;
        }
    }
}

#[cfg(windows)]
impl Drop for Tree {
    fn drop(&mut self) {
        if !self.job.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.job);
            }
        }
    }
}

// ---------------------------------------------------------------- the runner

/// Everything one execution needs, already checked.
pub struct Spec {
    pub program: PathBuf,
    pub args: Vec<String>,
    /// Windows cmd: pass the script path raw, quoted for cmd.exe.
    pub cmd_file: Option<String>,
    pub cwd: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    pub stdin: Option<String>,
    pub timeout: Duration,
    pub key: Option<(String, String)>,
    pub log: Option<PathBuf>,
    /// (name, value) of every secret to mask; the name may be "".
    pub redact: Vec<(String, String)>,
    /// What names this process in its command line (the temp script, or
    /// the program for shell none). Some: write a process record while it
    /// runs, so a restart can find it (see reap_leftovers()).
    pub marker: Option<String>,
}

impl Spec {
    fn quick(program: PathBuf, args: Vec<String>, timeout: Duration) -> Spec {
        Spec { program, args, cmd_file: None, cwd: None, env: vec![], stdin: None, timeout, key: None, log: None, redact: vec![], marker: None }
    }
}

pub struct Outcome {
    pub exit_code: i64,
    pub timed_out: bool,
    pub cancelled: bool,
    pub stdout: String,
    pub stderr: String,
    pub stdout_bytes: u64,
    pub stderr_bytes: u64,
    pub ms: i64,
}

fn drain(mut r: impl Read + Send + 'static, is_err: bool, shared: Arc<Mutex<Shared>>, secrets: Vec<(String, String)>, done: mpsc::Sender<()>) {
    std::thread::spawn(move || {
        let mut masker = Masker::new(&secrets);
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let m = masker.push(&buf[..n]);
                    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
                    if s.closed {
                        return;
                    }
                    s.take(is_err, &m);
                }
            }
        }
        let rest = masker.finish();
        shared.lock().unwrap_or_else(|e| e.into_inner()).take(is_err, &rest);
        let _ = done.send(());
    });
}

fn fire_progress(run: &str, step: &str, shared: &Arc<Mutex<Shared>>, last: &mut u64) {
    let (bytes, tail) = {
        let s = shared.lock().unwrap_or_else(|e| e.into_inner());
        (s.out.total + s.err.total, s.tail())
    };
    if bytes == *last {
        return;
    }
    *last = bytes;
    let mut d = DataObject::new();
    d.put_string("run", run);
    d.put_string("step", step);
    d.put_int("bytes", bytes as i64);
    d.put_string("tail", &tail);
    flowlang::appserver::fire_event("automations", "step_output", d);
}

/// Spawns, drains, times out or cancels, and kills the whole tree.
/// Err only when the program could not be started.
pub fn spawn_and_wait(spec: Spec) -> Result<Outcome, String> {
    let started = Instant::now();
    let mut cmd = Command::new(&spec.program);
    cmd.args(&spec.args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Some(f) = &spec.cmd_file {
            // cmd.exe has its own quoting: /s strips the outer pair.
            cmd.raw_arg(format!("\"\"{}\"\"", f));
        }
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    {
        if let Some(f) = &spec.cmd_file {
            cmd.arg(f);
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    if let Some(c) = &spec.cwd {
        cmd.current_dir(c);
    }
    for (k, v) in &spec.env {
        cmd.env(k, v);
    }
    cmd.stdin(if spec.stdin.is_some() { Stdio::piped() } else { Stdio::null() });
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let log = match &spec.log {
        Some(p) => {
            let f = std::fs::OpenOptions::new().create(true).append(true).open(p)
                .map_err(|e| format!("Could not open the step log {}: {}", p.display(), e))?;
            set_owner_only(p);
            Some(f)
        }
        None => None,
    };

    let running = Arc::new(Running { cancel: AtomicBool::new(false) });
    let _guard = match &spec.key {
        Some((r, s)) => {
            let k = reg_key(r, s);
            registry().lock().unwrap_or_else(|e| e.into_inner()).insert(k.clone(), running.clone());
            RegGuard(Some(k))
        }
        None => RegGuard(None),
    };

    let mut child = cmd.spawn().map_err(|e| format!("Could not start {}: {}", spec.program.display(), e))?;
    let tree = Tree::attach(&child);
    let _record = match &spec.marker {
        Some(m) => write_proc_record(child.id(), m, &spec.key, now_ms()),
        None => ProcRecord(None),
    };

    let shared = Arc::new(Mutex::new(Shared { out: Captured::new(KEEP), err: Captured::new(KEEP), recent: Vec::new(), log, lines: LogLines::default(), closed: false }));
    let (tx, rx) = mpsc::channel::<()>();
    if let Some(o) = child.stdout.take() {
        drain(o, false, shared.clone(), spec.redact.clone(), tx.clone());
    }
    if let Some(e) = child.stderr.take() {
        drain(e, true, shared.clone(), spec.redact.clone(), tx.clone());
    }
    drop(tx);
    if let (Some(mut w), Some(text)) = (child.stdin.take(), spec.stdin.clone()) {
        std::thread::spawn(move || {
            let _ = w.write_all(text.as_bytes());
            // dropping w closes stdin
        });
    }

    let deadline = started + spec.timeout;
    let mut timed_out = false;
    let mut cancelled = false;
    let mut last_tick = Instant::now();
    let mut last_bytes = 0u64;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) => {}
            Err(_) => break None,
        }
        if running.cancel.load(Ordering::SeqCst) {
            cancelled = true;
        } else if Instant::now() >= deadline {
            timed_out = true;
        }
        if cancelled || timed_out {
            tree.kill(&mut child);
            break child.try_wait().ok().flatten();
        }
        if let Some((r, s)) = &spec.key {
            if last_tick.elapsed() >= Duration::from_secs(1) {
                last_tick = Instant::now();
                fire_progress(r, s, &shared, &mut last_bytes);
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    // Whatever the script left running in its group goes too.
    tree.sweep(Instant::now() + GRACE);

    // Bounded: a descendant that escaped the tree can hold a pipe open.
    let until = Instant::now() + DRAIN_WAIT;
    let mut finished = 0;
    while finished < 2 {
        let left = until.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(()) => finished += 1,
            Err(_) => break,
        }
    }
    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
    let rest = s.lines.finish();
    s.lines_out(&rest);
    s.closed = true;
    if let Some(f) = s.log.as_mut() {
        let _ = f.flush();
    }
    s.log = None;
    let out = Outcome {
        exit_code: status.and_then(|st| st.code()).map(|c| c as i64).unwrap_or(-1),
        timed_out,
        cancelled,
        stdout: s.out.text(),
        stderr: s.err.text(),
        stdout_bytes: s.out.total,
        stderr_bytes: s.err.total,
        ms: started.elapsed().as_millis() as i64,
    };
    drop(s);
    if let Some((r, st)) = &spec.key {
        fire_progress(r, st, &shared, &mut last_bytes);
    }
    Ok(out)
}

// ---------------------------------------------------------------- params

/// A string param that may arrive as a string, a number or null.
pub fn text_param(d: &Data) -> Option<String> {
    match d {
        Data::DString(s) => Some(s.clone()),
        Data::DInt(i) => Some(i.to_string()),
        Data::DFloat(f) => Some(f.to_string()),
        Data::DBoolean(b) => Some(b.to_string()),
        _ => None,
    }
}

/// A list of strings: a JSON array, or a string holding one.
pub fn list_param(d: &Data, name: &str) -> Result<Option<Vec<String>>, String> {
    let arr = match d {
        Data::DNull => return Ok(None),
        Data::DArray(_) => d.array(),
        Data::DString(s) if s.trim().is_empty() => return Ok(None),
        Data::DString(s) => {
            let o = DataObject::try_from_string(&format!("{{\"a\":{}}}", s))
                .map_err(|_| format!("{} must be a JSON array of strings.", name))?;
            match o.get_property("a") {
                Data::DArray(_) => o.get_array("a"),
                _ => return Err(format!("{} must be a JSON array of strings.", name)),
            }
        }
        _ => return Err(format!("{} must be a JSON array of strings.", name)),
    };
    let mut v = Vec::new();
    for x in arr.objects() {
        match text_param(&x) {
            Some(s) => v.push(s),
            None => return Err(format!("{} must be a JSON array of strings.", name)),
        }
    }
    Ok(Some(v))
}

/// `redact`: the secrets to mask, as [{"name": "pg", "value": "…"}] (masked
/// as ••••(pg)) or, for compatibility, plain values ["…"] (masked as a bare
/// ••••); a JSON array or a string holding one. The two kinds may mix.
pub fn secrets_param(d: &Data) -> Result<Vec<(String, String)>, String> {
    const BAD: &str = "redact must be a JSON array of {\"name\", \"value\"} objects or of strings.";
    let arr = match d {
        Data::DNull => return Ok(vec![]),
        Data::DArray(_) => d.array(),
        Data::DString(s) if s.trim().is_empty() => return Ok(vec![]),
        Data::DString(s) => {
            let o = DataObject::try_from_string(&format!("{{\"a\":{}}}", s)).map_err(|_| BAD.to_string())?;
            match o.get_property("a") {
                Data::DArray(_) => o.get_array("a"),
                _ => return Err(BAD.to_string()),
            }
        }
        _ => return Err(BAD.to_string()),
    };
    let mut v = Vec::new();
    for x in arr.objects() {
        match &x {
            Data::DObject(_) => {
                let o = x.object();
                let value = if o.has("value") { text_param(&o.get_property("value")) } else { None }.ok_or_else(|| BAD.to_string())?;
                let name = if o.has("name") { text_param(&o.get_property("name")).unwrap_or_default() } else { String::new() };
                v.push((name, value));
            }
            _ => v.push((String::new(), text_param(&x).ok_or_else(|| BAD.to_string())?)),
        }
    }
    Ok(v)
}

/// An object of strings: a JSON object, or a string holding one.
pub fn map_param(d: &Data, name: &str) -> Result<Vec<(String, String)>, String> {
    let o = match d {
        Data::DNull => return Ok(vec![]),
        Data::DObject(_) => d.object(),
        Data::DString(s) if s.trim().is_empty() => return Ok(vec![]),
        Data::DString(s) => DataObject::try_from_string(s).map_err(|_| format!("{} must be a JSON object.", name))?,
        _ => return Err(format!("{} must be a JSON object.", name)),
    };
    let mut v = Vec::new();
    for (k, x) in o.objects() {
        let s = match &x {
            Data::DNull => String::new(),
            _ => text_param(&x).ok_or_else(|| format!("{}.{} must be text, not an object or a list.", name, k))?,
        };
        v.push((k, s));
    }
    Ok(v)
}

/// timeout_secs: absent or 0 = default, at most `max`.
pub fn timeout_param(d: &Data, default: u64, max: u64) -> Result<u64, String> {
    let n: i64 = match d {
        Data::DNull => 0,
        Data::DInt(i) => *i,
        Data::DFloat(f) => f.ceil() as i64,
        Data::DString(s) if s.trim().is_empty() => 0,
        Data::DString(s) => s.trim().parse::<i64>().map_err(|_| "timeout_secs must be a whole number of seconds.".to_string())?,
        _ => return Err("timeout_secs must be a whole number of seconds.".to_string()),
    };
    if n < 0 || n as u64 > max {
        return Err(format!("timeout_secs must be between 0 and {} (0 means the default, {} s).", max, default));
    }
    Ok(if n == 0 { default } else { n as u64 })
}

fn opt_id(d: &Data, name: &str) -> Result<Option<String>, String> {
    match text_param(d) {
        None => Ok(None),
        Some(s) if s.is_empty() => Ok(None),
        Some(s) if valid_id(&s) => Ok(Some(s)),
        Some(_) => Err(format!("{} must be an id (letters, digits, _ and - only).", name)),
    }
}

fn get_param(o: &DataObject, k: &str) -> Data {
    if o.has(k) { o.get_property(k) } else { Data::DNull }
}

/// The run folder holding a run's record, found by its id.
fn run_folder(automation_id: &Option<String>, run_id: &str) -> Result<Option<PathBuf>, String> {
    if let Some(a) = automation_id {
        return Ok(Some(sub_dir(&["runs", a, run_id])?));
    }
    let runs = root().join("runs");
    if let Ok(rd) = std::fs::read_dir(&runs) {
        for e in rd.flatten() {
            let a = e.file_name().to_string_lossy().to_string();
            if valid_id(&a) && e.path().join(format!("{}.json", run_id)).is_file() {
                return Ok(Some(sub_dir(&["runs", &a, run_id])?));
            }
        }
    }
    Ok(None)
}

/// An absolute path (relative to the instance folder), without the
/// Windows \\?\ prefix canonicalize would add.
pub fn absolute(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

/// Deletes the private temp folder holding the script, however the run ends.
struct TempDir(Option<PathBuf>);

impl Drop for TempDir {
    fn drop(&mut self) {
        if let Some(d) = &self.0 {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

fn private_dir(p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    {
        let _ = p;
    }
}

/// The command and the engine both land here. `o` holds the command's
/// params; absent ones are treated as null.
pub fn run_script(o: &DataObject) -> DataObject {
    let shell = text_param(&get_param(o, "shell")).unwrap_or_default();
    run_with(
        &shell,
        &get_param(o, "script"),
        &get_param(o, "argv"),
        &get_param(o, "cwd"),
        &get_param(o, "env"),
        &get_param(o, "stdin"),
        &get_param(o, "timeout_secs"),
        &get_param(o, "run_id"),
        &get_param(o, "step_id"),
        &get_param(o, "automation_id"),
        &get_param(o, "redact"),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_with(shell: &str, script: &Data, argv: &Data, cwd: &Data, env: &Data, stdin: &Data, timeout_secs: &Data,
                run_id: &Data, step_id: &Data, automation_id: &Data, redact: &Data) -> DataObject {
    match prepare_and_run(shell, script, argv, cwd, env, stdin, timeout_secs, run_id, step_id, automation_id, redact) {
        Ok(o) => o,
        Err(msg) => reply_err(&msg),
    }
}

#[allow(clippy::too_many_arguments)]
fn prepare_and_run(shell: &str, script: &Data, argv: &Data, cwd: &Data, env: &Data, stdin: &Data, timeout_secs: &Data,
                   run_id: &Data, step_id: &Data, automation_id: &Data, redact: &Data) -> Result<DataObject, String> {
    let os = std::env::consts::OS;
    let mut shell = shell.trim().to_lowercase();
    if shell.is_empty() {
        shell = "default".to_string();
    }
    if !SHELLS.contains(&shell.as_str()) {
        return Err(format!("'{}' isn't a shell this runner knows. Use one of: {}.", shell, SHELLS.join(", ")));
    }
    let env = map_param(env, "env")?;
    let redact = secrets_param(redact)?;
    let timeout = timeout_param(timeout_secs, DEFAULT_TIMEOUT_SECS, MAX_TIMEOUT_SECS)?;
    let run_id = opt_id(run_id, "run_id")?;
    let step_id = opt_id(step_id, "step_id")?;
    let automation_id = opt_id(automation_id, "automation_id")?;
    let stdin = text_param(stdin);

    // The PATH the program will see is the one the shell is found on.
    let path_var = env.iter().rev()
        .find(|(k, _)| if os == "windows" { k.eq_ignore_ascii_case("PATH") } else { k == "PATH" })
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| std::env::var("PATH").unwrap_or_default());

    if shell == "default" {
        let avail: Vec<&str> = ["powershell", "pwsh"].into_iter().filter(|s| os == "windows" && find_shell(s, &path_var).is_some()).collect();
        shell = default_shell(os, &avail);
    }

    let cwd = match text_param(cwd) {
        Some(c) if !c.trim().is_empty() => {
            let p = PathBuf::from(c.trim());
            if !p.is_dir() {
                return Err(format!("The working folder {} doesn't exist on {}.", p.display(), machine_name()));
            }
            p
        }
        _ => absolute(&sub_dir(&["work"])?),
    };

    // The script goes to a file in a private temp folder, never on a command line.
    let mut temp = TempDir(None);
    let (script_path, argv) = if shell == "none" {
        let a = list_param(argv, "argv")?.unwrap_or_default();
        (String::new(), a)
    } else {
        let text = match script {
            Data::DNull => return Err(format!("Give the script to run with {}.", shell)),
            d => text_param(d).ok_or_else(|| "script must be text.".to_string())?,
        };
        let tmp_root = sub_dir(&["tmp"])?;
        private_dir(&tmp_root);
        let dir = absolute(&sub_dir(&["tmp", &new_id()])?);
        private_dir(&dir);
        temp.0 = Some(dir.clone());
        let file = dir.join(format!("script.{}", script_extension(&shell)));
        std::fs::write(&file, script_bytes(&shell, &text))
            .map_err(|e| format!("Could not write the script file: {}", e))?;
        set_owner_only(&file);
        (file.display().to_string(), vec![])
    };

    let mut planned = plan(os, &shell, &script_path, &argv)?;
    let program = if shell == "none" {
        let p = PathBuf::from(&planned[0]);
        if p.components().count() > 1 {
            if !p.is_file() {
                return Err(format!("{} doesn't exist on {}.", p.display(), machine_name()));
            }
            p
        } else {
            find_program(&planned[0], &path_var).ok_or_else(|| format!("{} isn't on PATH on {} ({}).", planned[0], machine_name(), this_os_label()))?
        }
    } else {
        find_shell(&shell, &path_var).ok_or_else(|| missing_shell_message(&machine_name(), &this_os_label(), &shell))?
    };
    planned.remove(0);
    let mut cmd_file = None;
    if shell == "cmd" {
        // cmd /d /s /c ""<file>"": the file goes in raw (see spawn_and_wait()).
        cmd_file = planned.pop();
        planned.insert(1, "/s".to_string());
    }

    let mut full_env = env.clone();
    if let Some(r) = &run_id {
        full_env.push(("NEWBOUND_AUTOMATION_RUN".to_string(), r.clone()));
    }
    if let Some(s) = &step_id {
        full_env.push(("NEWBOUND_AUTOMATION_STEP".to_string(), s.clone()));
    }

    let (key, log) = match (&run_id, &step_id) {
        (Some(r), Some(s)) => {
            let log = run_folder(&automation_id, r)?.map(|d| absolute(&d).join(format!("{}.log", s)));
            (Some((r.clone(), s.clone())), log)
        }
        _ => (None, None),
    };
    let log_name = log.as_ref().map(|p| p.display().to_string());

    let spec = Spec {
        program: program.clone(),
        args: planned,
        cmd_file,
        cwd: Some(cwd),
        env: full_env,
        stdin,
        timeout: Duration::from_secs(timeout),
        key,
        log,
        redact,
        marker: Some(if script_path.is_empty() { program.display().to_string() } else { script_path.clone() }),
    };
    let out = spawn_and_wait(spec)?;
    drop(temp);

    let mut r = DataObject::new();
    r.put_string("status", "ok");
    r.put_boolean("ok", out.exit_code == 0 && !out.timed_out && !out.cancelled);
    r.put_int("exit_code", out.exit_code);
    r.put_boolean("timed_out", out.timed_out);
    r.put_boolean("cancelled", out.cancelled);
    r.put_string("stdout", &out.stdout);
    r.put_string("stderr", &out.stderr);
    r.put_int("stdout_bytes", out.stdout_bytes as i64);
    r.put_int("stderr_bytes", out.stderr_bytes as i64);
    r.put_int("ms", out.ms);
    r.put_string("shell", &shell);
    r.put_string("program", &program.display().to_string());
    r.put_string("os", os);
    r.put_boolean("as_root", as_root());
    r.put_int("timeout_secs", timeout as i64);
    match log_name {
        Some(l) => r.put_string("log", &l),
        None => r.put_null("log"),
    }
    if out.timed_out {
        r.put_string("error", &format!("Stopped after the {} s timeout.", timeout));
    } else if out.cancelled {
        r.put_string("error", "Cancelled.");
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn plans_for_every_os() {
        for os in ["linux", "macos", "windows", "freebsd"] {
            assert_eq!(plan(os, "sh", "/t/script.sh", &[]).unwrap(), s(&["sh", "/t/script.sh"]));
            assert_eq!(plan(os, "bash", "/t/script.sh", &[]).unwrap(), s(&["bash", "/t/script.sh"]));
            assert_eq!(plan(os, "zsh", "/t/script.sh", &[]).unwrap(), s(&["zsh", "/t/script.sh"]));
            assert_eq!(plan(os, "pwsh", "f.ps1", &[]).unwrap(),
                       s(&["pwsh", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", "f.ps1"]));
            assert_eq!(plan(os, "powershell", "f.ps1", &[]).unwrap()[0], "powershell");
            assert_eq!(plan(os, "python", "f.py", &[]).unwrap(), s(&["python3", "-I", "f.py"]));
            assert_eq!(plan(os, "none", "", &s(&["printf", "%s", "a b"])).unwrap(), s(&["printf", "%s", "a b"]));
            assert!(plan(os, "none", "", &[]).is_err());
            assert!(plan(os, "fish", "f", &[]).is_err());
            assert!(plan(os, "default", "f", &[]).is_err());
        }
        assert_eq!(plan("windows", "cmd", "C:\\t\\script.cmd", &[]).unwrap(), s(&["cmd", "/d", "/c", "C:\\t\\script.cmd"]));
        for os in ["linux", "macos", "freebsd"] {
            let e = plan(os, "cmd", "f.cmd", &[]).unwrap_err();
            assert!(e.contains("only exists on Windows"), "{}", e);
        }
    }

    #[test]
    fn default_shell_per_os() {
        assert_eq!(default_shell("linux", &[]), "sh");
        assert_eq!(default_shell("macos", &["pwsh"]), "sh");
        assert_eq!(default_shell("freebsd", &[]), "sh");
        assert_eq!(default_shell("windows", &["powershell", "pwsh"]), "powershell");
        assert_eq!(default_shell("windows", &["pwsh"]), "pwsh");
        // Nothing found: still powershell, so the reply names what is missing.
        assert_eq!(default_shell("windows", &[]), "powershell");
    }

    #[test]
    fn extensions_and_line_endings() {
        assert_eq!(script_extension("sh"), "sh");
        assert_eq!(script_extension("bash"), "sh");
        assert_eq!(script_extension("pwsh"), "ps1");
        assert_eq!(script_extension("powershell"), "ps1");
        assert_eq!(script_extension("cmd"), "cmd");
        assert_eq!(script_extension("python"), "py");
        assert_eq!(line_endings("cmd"), "\r\n");
        assert_eq!(line_endings("sh"), "\n");
        assert_eq!(script_bytes("cmd", "echo a\necho b\r\n"), b"echo a\r\necho b\r\n".to_vec());
        assert_eq!(script_bytes("sh", "echo a\r\necho b\n"), b"echo a\necho b\n".to_vec());
        let ps = script_bytes("powershell", "Write-Output 'é'\n");
        assert_eq!(&ps[..3], &[0xEF, 0xBB, 0xBF]);
        assert_eq!(&ps[3..], "Write-Output 'é'\n".as_bytes());
        // Nothing else changes: quotes, $, backticks, unicode.
        let t = "echo \"$HOME\" '`x`' ünï ✓\n";
        assert_eq!(script_bytes("bash", t), t.as_bytes().to_vec());
    }

    #[test]
    fn missing_shell_sentences() {
        let m = missing_shell_message("gx10", "Linux", "bash");
        assert_eq!(m, "bash isn't installed on gx10 (Linux). Use sh, or install bash.");
        let w = missing_shell_message("PC", "Windows", "pwsh");
        assert!(w.contains("Use powershell"), "{}", w);
        assert!(missing_shell_message("mac", "macOS", "powershell").contains("pwsh"));
        assert!(missing_shell_message("pi", "Linux", "python").contains("python3"));
    }

    #[test]
    fn os_labels() {
        assert_eq!(os_label("linux", true, false), "NixOS");
        assert_eq!(os_label("linux", false, true), "Linux on a Raspberry Pi");
        assert_eq!(os_label("macos", false, false), "macOS");
        assert_eq!(os_label("windows", false, false), "Windows");
        assert_eq!(os_label("haiku", false, false), "haiku");
    }

    #[test]
    fn path_lookup_per_os() {
        assert_eq!(path_candidates("bash", "/run/current-system/sw/bin:/usr/bin:", "linux", ""),
                   s(&["/run/current-system/sw/bin/bash", "/usr/bin/bash"]));
        assert_eq!(path_candidates("pwsh", "/opt/homebrew/bin:/usr/bin", "macos", ""),
                   s(&["/opt/homebrew/bin/pwsh", "/usr/bin/pwsh"]));
        let w = path_candidates("powershell", "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\;\"C:\\Program Files\\PowerShell\\7\"", "windows", ".COM;.EXE");
        assert_eq!(w, s(&[
            "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.com",
            "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
            "C:\\Program Files\\PowerShell\\7\\powershell.com",
            "C:\\Program Files\\PowerShell\\7\\powershell.exe",
        ]));
        // A name that already has an extension is tried as is first; empty PATHEXT has a default.
        let c = path_candidates("cmd.exe", "C:\\Windows\\System32", "windows", "");
        assert_eq!(c[0], "C:\\Windows\\System32\\cmd.exe");
        assert!(c.contains(&"C:\\Windows\\System32\\cmd.exe.exe".to_string()));
    }

    #[test]
    fn masks_every_form() {
        let secrets = unnamed(&s(&["hunter22", "abc"]));
        assert_eq!(mask("pw=hunter22.", &secrets), "pw=••••.");
        assert_eq!(mask(&format!("b64 {}", base64_std("hunter22")), &secrets), "b64 ••••");
        assert_eq!(mask("u=p%40ss+w0rd&x", &unnamed(&s(&["p@ss w0rd"]))), "u=••••&x");
        assert_eq!(mask("u=p%40ss%20w0rd", &unnamed(&s(&["p@ss w0rd"]))), "u=••••");
        // With a name, the mask says which secret it hides.
        assert_eq!(mask("pw=hunter22.", &[("pg".to_string(), "hunter22".to_string())]), "pw=••••(pg).");
        // Short values are never masked.
        assert_eq!(mask("abc", &secrets), "abc");
        assert_eq!(base64_std("hunter22"), "aHVudGVyMjI=");
        assert_eq!(base64_std("ab"), "YWI=");
        assert_eq!(base64_url("??>>"), "Pz8-Pg");
    }

    #[test]
    fn leftover_proof() {
        assert_eq!(parse_etime("05:07"), Some(307));
        assert_eq!(parse_etime("1:02:03"), Some(3723));
        assert_eq!(parse_etime("2-01:00:00"), Some(2 * 86_400 + 3600));
        assert_eq!(parse_etime("x"), None);
        assert_eq!(parse_ps_line("   00:12 sh /n/runtime/automations/tmp/abc/script.sh\n"),
            Some((12, "sh /n/runtime/automations/tmp/abc/script.sh".to_string())));
        assert_eq!(parse_ps_line(""), None);
        let m = "/n/runtime/automations/tmp/abc/script.sh";
        let now = 1_000_000_000;
        // Ours: names the script and started when recorded.
        assert!(is_same_process(12, "sh /n/runtime/automations/tmp/abc/script.sh", m, now - 12_400, now));
        // Another program on the same pid, or the same script path started later.
        assert!(!is_same_process(12, "sleep 300", m, now - 12_400, now));
        assert!(!is_same_process(2, "sh /n/runtime/automations/tmp/abc/script.sh", m, now - 60_000, now));
        assert!(!is_same_process(12, "anything", "", now - 12_000, now));
    }

    #[test]
    fn redact_takes_names_and_plain_values() {
        let d = Data::DString(r#"[{"name":"pg","value":"hunter22"},"plainvalue",{"value":"nameless"}]"#.to_string());
        assert_eq!(secrets_param(&d).unwrap(), vec![
            ("pg".to_string(), "hunter22".to_string()),
            (String::new(), "plainvalue".to_string()),
            (String::new(), "nameless".to_string()),
        ]);
        assert!(secrets_param(&Data::DNull).unwrap().is_empty());
        assert!(secrets_param(&Data::DString("[{\"name\":\"x\"}]".to_string())).is_err());
        assert!(secrets_param(&Data::DInt(3)).is_err());
    }

    #[test]
    fn masker_catches_a_secret_split_across_chunks() {
        let mut m = Masker::new(&unnamed(&s(&["supersecret"])));
        let mut out = Vec::new();
        for chunk in ["xx super", "sec", "ret yy supersecret", "!"] {
            out.extend(m.push(chunk.as_bytes()));
        }
        out.extend(m.finish());
        assert_eq!(String::from_utf8(out).unwrap(), "xx •••• yy ••••!");
        let mut none = Masker::new(&[]);
        assert_eq!(none.push(b"abc"), b"abc".to_vec());
    }

    #[test]
    fn log_lines_stay_whole_however_the_streams_interleave() {
        let mut l = LogLines::default();
        let mut log = Vec::new();
        log.extend(l.push(false, b"p"));
        log.extend(l.push(true, b"b6"));
        log.extend(l.push(false, b"w=1\nsec"));
        log.extend(l.push(true, b"4=2\n"));
        log.extend(l.push(false, b"ond\nlast"));
        log.extend(l.push(true, b"tail"));
        log.extend(l.finish());
        assert_eq!(String::from_utf8(log).unwrap(), "pw=1\n[stderr] b64=2\nsecond\nlast\n[stderr] tail\n");
        // A very long line is cut into log lines of LOG_LINE_MAX bytes.
        let mut l = LogLines::default();
        let out = l.push(false, &vec![b'x'; LOG_LINE_MAX + 10]);
        assert_eq!(out.len(), LOG_LINE_MAX + 1);
        assert_eq!(l.finish().len(), 11);
        // The live tail shows unfinished lines whole, each stream apart.
        let mut l = LogLines::default();
        assert!(l.push(false, b"p").is_empty());
        assert!(l.push(true, b"b6").is_empty());
        assert_eq!(l.pending(), b"p\n[stderr] b6\n".to_vec());
        assert_eq!(tail_text(b"aaa\nbbb\nccc\n", 6), "ccc\n");
        assert_eq!(tail_text(b"ab\n", 6), "ab\n");
    }

    #[test]
    fn masking_holds_a_split_secret_through_every_chunking() {
        // Every way of cutting the stream in two: the secret never leaves whole or in part.
        let secret = "Tr0ub@dor 3x".to_string();
        let text = format!("a {} b {} c\n", secret, base64_std(&secret));
        for cut in 0..text.len() {
            let mut m = Masker::new(&[("pw".to_string(), secret.clone())]);
            let mut out = m.push(&text.as_bytes()[..cut]);
            out.extend(m.push(&text.as_bytes()[cut..]));
            out.extend(m.finish());
            assert_eq!(String::from_utf8(out).unwrap(), "a ••••(pw) b ••••(pw) c\n", "cut at {}", cut);
        }
    }

    #[test]
    fn capture_keeps_head_and_tail() {
        let mut c = Captured::new(4);
        c.push(b"abcdefghij");
        c.push(b"klmn");
        assert_eq!(c.total, 14);
        assert_eq!(c.text(), "abcd\n… 6 bytes cut …\nklmn");
        let mut small = Captured::new(4);
        small.push(b"abcdef");
        assert_eq!(small.text(), "abcdef");
        let mut big = Captured::new(KEEP);
        for _ in 0..50 {
            big.push(&vec![b'x'; 100_000]);
        }
        let t = big.text();
        assert!(t.contains("… 3951424 bytes cut …"), "{}", &t[KEEP..KEEP + 40]);
    }
}

pub fn execute(o: DataObject) -> DataObject {
    use std::panic;
    for p in ["shell", "script", "argv", "cwd", "env", "stdin", "timeout_secs", "run_id", "step_id", "automation_id", "redact"] {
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
        let arg_0: String = o.get_string("shell");
        let arg_1: Data = o.get_property("script");
        let arg_2: Data = o.get_property("argv");
        let arg_3: Data = o.get_property("cwd");
        let arg_4: Data = o.get_property("env");
        let arg_5: Data = o.get_property("stdin");
        let arg_6: Data = o.get_property("timeout_secs");
        let arg_7: Data = o.get_property("run_id");
        let arg_8: Data = o.get_property("step_id");
        let arg_9: Data = o.get_property("automation_id");
        let arg_10: Data = o.get_property("redact");
        run(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6, arg_7, arg_8, arg_9, arg_10)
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

pub fn run(shell: String, script: Data, argv: Data, cwd: Data, env: Data, stdin: Data, timeout_secs: Data, run_id: Data, step_id: Data, automation_id: Data, redact: Data) -> DataObject {
run_with(&shell, &script, &argv, &cwd, &env, &stdin, &timeout_secs, &run_id, &step_id, &automation_id, &redact)

}
