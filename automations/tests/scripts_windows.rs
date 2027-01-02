//! Script steps on Windows (test campaign phase 2, AUTO-T49..T53): the
//! cases tests/scripts.rs proves with sh on Unix, with PowerShell here.
//! The whole file is Windows-only; CI runs it on windows-latest.
//!
//! A process is "alive" when tasklist lists its pid. The scripts print
//! their own pid ($PID) and their child's, so the test can look for both.
#![cfg(windows)]
#![allow(dead_code)]

mod common;
use common::*;

use ndata::dataobject::DataObject;
use std::fs;
use std::time::{Duration, Instant};

const PARAMS: [&str; 11] = ["shell", "script", "argv", "cwd", "env", "stdin", "timeout_secs", "run_id", "step_id", "automation_id", "redact"];

fn args(given: &[(&str, &str)]) -> String {
    let mut parts = Vec::new();
    for p in PARAMS {
        let v = given.iter().find(|(k, _)| *k == p).map(|(_, v)| v.to_string());
        let v = v.unwrap_or_else(|| if p == "shell" { "\"\"".to_string() } else { "null".to_string() });
        parts.push(format!("\"{}\":{}", p, v));
    }
    format!("{{{}}}", parts.join(","))
}

fn js(s: &str) -> String {
    let mut o = DataObject::new();
    o.put_string("s", s);
    let t = o.to_string();
    t[5..t.len() - 1].to_string()
}

fn ran(c: &mut Client, given: &[(&str, &str)]) -> DataObject {
    let j = c.exec_cmd("automations", "scripts", "run", &args(given)).json();
    assert_eq!(j.get_string("status"), "ok", "the script should have run: {}", j.to_string());
    j
}

fn alive(pid: i64) -> bool {
    let out = std::process::Command::new("tasklist").args(["/FI", &format!("PID eq {}", pid), "/NH", "/FO", "CSV"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).contains(&format!("\"{}\"", pid))
}

/// The numbers a script printed one per line (its pid, its child's).
fn pids(stdout: &str) -> Vec<i64> {
    stdout.lines().filter_map(|l| l.trim().parse().ok()).collect()
}

/// A PowerShell script that prints its pid, starts a child that lives a
/// minute (ping), prints the child's pid, then waits.
const TREE: &str = "Write-Output $PID\n\
$c = Start-Process -FilePath ping.exe -ArgumentList '-n','60','127.0.0.1' -NoNewWindow -PassThru\n\
Write-Output $c.Id\n\
Start-Sleep -Seconds 60\n";

/// AUTO-T49: the default shell on Windows is Windows PowerShell, and the
/// script's text (quotes, $, backticks, a here-string) reaches it as written.
#[test]
fn w49_the_default_shell_runs_powershell_text_unchanged() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let script = "$s = @'\nquotes \" ' and $HOME and `n and $(id)\n'@\nWrite-Output $s\nWrite-Output 'second line'\n";
    let j = ran(&mut c, &[("shell", "\"\""), ("script", &js(script))]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert_eq!(j.get_string("shell"), "powershell", "{}", j.to_string());
    assert_eq!(j.get_string("stdout").replace("\r\n", "\n"), "quotes \" ' and $HOME and `n and $(id)\nsecond line\n");
}

/// AUTO-T49: non-ASCII text a PowerShell script writes comes back exact
/// (the .ps1 is written with a UTF-8 BOM; the output is read as UTF-8).
#[test]
fn w49_powershell_output_keeps_non_ascii_text() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"powershell\""), ("script", &js("Write-Output 'ünïcödé ✓ 日本'\n"))]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert_eq!(j.get_string("stdout").trim_end(), "ünïcödé ✓ 日本", "{}", j.to_string());
}

/// AUTO-T50: a script past its timeout is stopped with everything it
/// started (the step's job object), not just the shell.
#[test]
fn w50_timeout_ends_the_whole_tree() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"powershell\""), ("script", &js(TREE)), ("timeout_secs", "8")]);
    assert!(j.get_boolean("timed_out"), "{}", j.to_string());
    assert!(!j.get_boolean("ok"));
    let p = pids(&j.get_string("stdout"));
    assert_eq!(p.len(), 2, "the script printed its pid and its child's: {}", j.to_string());
    let end = Instant::now() + Duration::from_secs(10);
    while (alive(p[0]) || alive(p[1])) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(!alive(p[0]), "the shell {} survived the timeout", p[0]);
    assert!(!alive(p[1]), "its child {} survived the timeout", p[1]);
}

/// AUTO-T51: Cancel during a script stops it and its child.
#[test]
fn w51_cancel_ends_the_whole_tree() {
    let inst = Instance::start();
    let mut runner = inst.login_admin();
    let t = std::thread::spawn(move || {
        runner.exec_cmd("automations", "scripts", "run",
            &args(&[("shell", "\"powershell\""), ("script", &js(TREE)), ("run_id", "\"w51\""), ("step_id", "\"s51\""), ("timeout_secs", "50")])).json()
    });
    let mut c = inst.login_admin();
    // Wait until the script has started its child (PowerShell starts slowly).
    std::thread::sleep(Duration::from_secs(6));
    let mut n = 0;
    let deadline = Instant::now() + Duration::from_secs(30);
    while n == 0 && Instant::now() < deadline {
        let r = c.exec_cmd("automations", "scripts", "cancel", r#"{"run_id":"w51","step_id":"s51"}"#).json();
        assert_eq!(r.get_string("status"), "ok", "{}", r.to_string());
        n = r.get_int("cancelled");
        if n == 0 { std::thread::sleep(Duration::from_millis(300)); }
    }
    assert_eq!(n, 1, "the step was never seen running");
    let j = t.join().unwrap();
    assert!(j.get_boolean("cancelled"), "{}", j.to_string());
    assert!(!j.get_boolean("timed_out"));
    let p = pids(&j.get_string("stdout"));
    assert_eq!(p.len(), 2, "the script printed its pid and its child's: {}", j.to_string());
    let end = Instant::now() + Duration::from_secs(10);
    while (alive(p[0]) || alive(p[1])) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(!alive(p[0]) && !alive(p[1]), "a process survived the cancel: {:?}", p);
}

/// AUTO-T52: a secret in a PowerShell script's environment is masked in
/// stdout, stderr and the .log, also when it is written in two halves.
#[test]
fn w52_secrets_are_masked_in_powershell_output() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let secret = "Tr0ub@dor 3x";
    let script = "Write-Output \"pw=$env:AU_S\"\n\
[Console]::Error.WriteLine(\"err=$env:AU_S\")\n\
[Console]::Out.Write('half Tr0ub'); [Console]::Out.Flush(); Start-Sleep -Milliseconds 1500\n\
[Console]::Out.WriteLine('@dor 3x')\n\
Write-Output done\n";
    let j = ran(&mut c, &[("shell", "\"powershell\""), ("script", &js(script)), ("env", &format!(r#"{{"AU_S":"{}"}}"#, secret)),
                          ("redact", &format!(r#"["{}"]"#, secret)), ("run_id", "\"w52\""), ("step_id", "\"s52\""), ("automation_id", "\"a52\"")]);
    let out = j.get_string("stdout").replace("\r\n", "\n");
    let err = j.get_string("stderr").replace("\r\n", "\n");
    assert_eq!(out, "pw=••••\nhalf ••••\ndone\n", "{}", j.to_string());
    assert_eq!(err, "err=••••\n", "{}", j.to_string());
    let log = fs::read_to_string(inst.data_dir().join("runs/a52/w52/s52.log")).unwrap();
    for part in ["Tr0ub", "@dor", "3x"] {
        assert!(!out.contains(part) && !err.contains(part) && !log.contains(part), "{:?} leaked: {:?} / {:?} / {:?}", part, out, err, log);
    }
}

/// AUTO-T53: a script that reads its input gets end-of-input at once when
/// the step gives none, so it can't hang.
#[test]
fn w53_stdin_is_closed_when_none_is_given() {
    let inst = Instance::start();
    let mut c = inst.login_admin();
    let j = ran(&mut c, &[("shell", "\"powershell\""), ("script", &js("$x = [Console]::In.ReadToEnd()\nWrite-Output \"got [$x]\"\n")), ("timeout_secs", "30")]);
    assert!(j.get_boolean("ok"), "{}", j.to_string());
    assert!(!j.get_boolean("timed_out"));
    assert_eq!(j.get_string("stdout").trim_end(), "got []", "{}", j.to_string());
}
