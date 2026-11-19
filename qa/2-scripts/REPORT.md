# Session 2 (SCRIPTS): report

Branch `scripts` from `foundation` at `d9f38ca`, worktree
`repositories/automations-wt/scripts`, instance `nb-auto-2` (HTTP 34202). Nothing pushed.

## What changed

| Ticket | Control | Commands | Commit |
|---|---|---|---|
| S1 runner, S2 per-OS planning, S3 shells, S4 cancel/progress/redaction | `automations.scripts` | `run`, `shells`, `cancel`, `test_scripts` | `3051de5` |
| H1 HTTP step | `automations.http` | `request`, `test_http` | `805983b` |
| S5 docs, this report | — | `docs/scripts.md`, `qa/2-scripts/REPORT.md` | `c7d4b63` |
| Review fix: whole log lines and tail, split-secret tests | `automations.scripts` | `run` | (the commit after `c7d4b63`) |

S1–S4 are one commit: the runner, its per-OS planning and the engine hooks are one module
(`scripts.run`'s code), and `shells`, `cancel` and `test_scripts` only call into it.

### `automations.scripts.run`

Params: `shell` (String; `""` = `default`) and, all `Any`: `script`, `argv`, `cwd`, `env`, `stdin`,
`timeout_secs`, `run_id`, `step_id`, `automation_id`, `redact`.

Reply: `{status: "ok", ok, exit_code, timed_out, cancelled, stdout, stderr, stdout_bytes,
stderr_bytes, ms, shell, program, os, as_root, timeout_secs, log, error?}`. `status: "err"` only
when it couldn't run (unknown shell, shell missing, cwd missing, bad params, spawn failed).

- Script → `runtime/automations/tmp/<id>/script.<ext>` (folders 700, file 600), deleted by a
  drop guard (success, failure, timeout, panic).
- Shells found on the effective `PATH` (the step's `env.PATH` when it sets one, else Newbound's);
  Windows honours `PATHEXT`, falls back to `%ComSpec%` for cmd.
- Tree kill: Unix process group (`process_group(0)`), libc `kill(-pgid, SIGTERM)`, `SIGKILL` 5 s
  later; Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, `TerminateJobObject`).
- Drain threads per stream, first + last 512 KB kept with `… N bytes cut …`; full streams appended
  to `runtime/automations/runs/<automation>/<run>/<step>.log` (mode 600) when `run_id` and
  `step_id` are set; bounded 5 s join.
- The `.log` is written in whole lines: each stream's bytes wait (in `LogLines`) until their
  newline, stderr lines get a `[stderr] ` prefix, a line over 64 KB is split, and an unfinished
  last line is ended with a newline at exit. So stdout and stderr never mix inside a line,
  whatever the timing. The live `step_output` tail is built the same way (whole lines, then each
  stream's unfinished line on its own). (Fixed after the checkpoint review: the first version
  appended raw chunks from both drain threads to the log and the tail, which interleaved
  mid-line under load.)
- Masking (`redact`): plain, base64 (padded and not), base64url, URL-encoded (`%20` and `+`), as
  `••••`, applied by a streaming masker that holds back (longest form − 1) bytes, so a secret split
  across two reads is still caught. Applied before the reply, the `.log` and every event.
- Live output: `automations` / `step_output` `{run, step, bytes, tail}` every ~1 s while output
  grows, plus one at the end.

### `automations.scripts.shells`, `cancel`

`shells` → `{os, os_label, machine, default, as_root, shells: [{name, path, version}], missing}`,
2 s per version probe, cached 60 s. `cancel(run_id, step_id)` → `{cancelled: n}`; `step_id` null
cancels every running script step of the run.

### `automations.http.request`

Params: `method`, `url` (String) and, all `Any`: `headers`, `query`, `json`, `body`, `form`,
`timeout_secs`, `follow_redirects`, `expect`, `redact`.

Reply: `{status: "ok", ok, method, http_status, headers, body_text, body_bytes, truncated, json,
ms, url, note?, error?}`. ureq 3.5.1 + rustls + webpki roots; verification always on; redirects
≤ 5, `Authorization` kept only on a same-host https redirect (ureq `RedirectAuthHeaders::SameHost`),
dropped for any other host. Body kept to 1 MB, counted up to 64 MB.

## S4 hook API for the engine (also appended to 00-COMMON §9.7)

- `crate::automations::scripts::run::run_script(&DataObject) -> DataObject`: same params and reply
  as the command; absent keys are null. The engine should pass `run_id`, `step_id`,
  `automation_id` (so the log lands in the run's folder; without it the runner looks for
  `runs/*/<run_id>.json`) and `redact` = the resolved secret values the step uses.
- `cancel_step(run_id, step_id) -> bool` and `cancel_run(run_id) -> usize` (same module): set a
  flag the runner checks every 20 ms; the runner then kills the tree and answers
  `cancelled: true`. Only for steps running on this instance: for a step on a peer, call
  `automations.scripts.cancel` on that peer.
- `mask(text, &[String]) -> String` (same module): the runner's masking, for the parent to unify
  with the engine's `redact` at merge.
- `crate::automations::http::request::http_request(&DataObject) -> DataObject`.
- Through the command dispatcher, pass every declared param (null when unused).

## Tests

| Suite | Result |
|---|---|
| Unit (`#[cfg(test)]`, whole crate) | 27 passed (18 new: whole log lines however the streams interleave, the live tail, a split secret at every cut point; plan/default shell for linux, macos, windows, freebsd; extensions, CRLF, BOM; missing-shell sentences; OS labels; PATH/PATHEXT lookup fixtures; masking in every form; split-secret masking; head/tail capture; version args; URL, query, form, expect, sentences) |
| `tests/scripts.rs` X01–X14, plus X15 (a secret written in two halves with a pause: never in stdout, stderr, the `.log` or any event) and X16 (2 × 20 000 lines at once: every log line whole, none lost) | 16 passed |
| `tests/http.rs` H01–H07, plus H08 admins-only, H09 in-store | 9 passed |
| Session 1's `records.rs`, `smoke.rs` | 13 passed (unchanged) |
| In-store `scripts.test_scripts` | 13 checks, all pass (on nb-auto-2 and in X12) |
| In-store `http.test_http` | 9 checks, all pass (on nb-auto-2 and in H09) |

Run: `cd automations && AUTOMATIONS_TEST_HOST=/home/gm/Desktop/nb-auto-host cargo test --release
--features=serde_support` → 65 passed, 0 failed.

**Under load** (after the review fix): X08, X15 and X16 run 40 times in a row while three workers
loop the whole suite and 16 CPU hogs run (load average up to 23 on 24 cores): **40/40 passed**, and
the 435 suite runs of the workers all passed. Before the fix the same loop gave 19/20 (X08: a
mixed line in the event tail).

A flake that isn't this session's: session 1's unit test
`engine::files::tests::atomic_write_replaces_and_leaves_no_temp_file` fails about 2 times in 360
when the unit-test binary runs 12 at a time (`Cannot lock an uninitialized SharedMutex`: `new_id()`
uses ndata before `ndata::init()` in a unit test). Reported to the parent; not touched here. After the runs, `ps` shows no `sleep` (or other
test) process left; X04 and X11 also check the script's process group is gone (`kill(-pgid, 0)`).

Not tested: the Windows Job Object and Windows shells at run time; macOS at run time; a real TLS
failure (no bad-certificate server here; the sentence is unit-tested); DNS failure end to end.

## Platforms

| Platform | Scripts | HTTP |
|---|---|---|
| Linux (this machine) | real: every test | real: every test |
| NixOS | fixture: PATH lookup under `/run/current-system/sw/bin`, NixOS label; the code has no fixed paths | same code as Linux |
| macOS (Apple Silicon) | `cargo check --target aarch64-apple-darwin` clean; pure tests; process-group code is the Linux code | type-checked |
| Windows | `cargo check --target x86_64-pc-windows-gnu` clean (Job Object, `raw_arg` for cmd, `CREATE_NO_WINDOW`); fixtures: plan, default shell, PATHEXT lookup, CRLF, `.ps1` BOM, sentences | type-checked with ureq's TLS feature off (ring's build needs a mingw C compiler, not installed here); not run |
| Raspberry Pi | 64-bit (`aarch64-unknown-linux-gnu`): type-checked clean | type-checked |

32-bit Raspberry Pi OS (`armv7-unknown-linux-gnueabihf`) can't be checked: **flowlang 0.3.47
itself doesn't compile there** (`rustcmd.rs:40`, transmute between types of different sizes).
That's core, not this crate; worth telling Marc.

## Crates added to `meta.json` (exact)

```
ureq = "=3.5.1"
windows-sys = { version = "=0.59.0", features = ["Win32_Foundation", "Win32_Security", "Win32_System_JobObjects", "Win32_System_Threading"] }
```

(`getrandom` and `sha2` kept.) ureq's default features: rustls with ring, webpki-roots, gzip.
`windows-sys` is only used under `cfg(windows)`, but the platform's dependency list has no
per-target section, so it's a plain dependency (it compiles to nothing elsewhere).

## Deviations from the spec, and why

1. **Extra params:** `automation_id` on `scripts.run` (the `.log` path is per automation and the
   runner otherwise only knows the run id; fallback: find `runs/*/<run_id>.json`); `redact` also
   on `http.request` (responses can echo secrets).
2. **Extra reply fields** (`stdout_bytes`, `stderr_bytes`, `log`, `timeout_secs`, `error`;
   `os_label`, `as_root`, `missing` on `shells`; `method`, `body_bytes`, `truncated`, `note` on
   HTTP). Nothing in the spec's shape changed.
3. **Leftovers are stopped on normal exit too**, not only on timeout/cancel: whatever the script
   leaves in its process group (job on Windows) gets SIGTERM, then SIGKILL after 5 s. Otherwise a
   backgrounded child keeps the output pipe open and outlives the step unseen. The docs say to use
   the service manager for anything long-running.
4. **cmd on Windows** runs as `cmd /d /s /c ""<file>""` (the script path passed raw), so an
   instance folder with spaces works; `plan()` returns the spec's `cmd /d /c <file>` and the spawner
   adds `/s` and the quoting.
5. **Line endings are normalised for every shell** (CRLF → LF for sh/bash/zsh/python/PowerShell,
   LF → CRLF for cmd), and `.ps1` files get a UTF-8 BOM (Windows PowerShell 5.1 otherwise reads
   them in the ANSI code page).
6. **`timeout_secs` above the maximum is refused** with a sentence, not clamped.
7. **`powershell` on macOS/Linux** is not mapped to `pwsh`; the sentence suggests `pwsh`.
8. **Windows Job Object race:** the child is assigned to the job right after spawn, not started
   suspended (std doesn't expose the main thread handle needed to resume it). A grandchild started
   in that first instant could escape the job.
9. **One commit for S1–S4** (see above).

## For Alex and Marc to decide

- **Local network:** HTTP steps may call `localhost` and private ranges (sysadmin use). Not
  restricted; say if it should be.
- **Proxies:** ureq honours `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` from Newbound's
  environment. Left on.
- **Hot reload while a script runs:** the cancel registry and the shells cache are statics in the
  dylib. If a new dylib generation loads while a script step runs, that step can't be cancelled
  through the new generation (it still stops at its timeout). Whether the old generation stays
  mapped while its threads run is a hotswap question for Marc.
- **32-bit Pi** (above).

## Process issues

- `tools/nb.py … call` takes about 6 s per call here (`get` about 3 s), while the harness makes
  the same login and `/app/exec` calls in milliseconds. Cause not investigated; it only slows
  iteration.
- An `imports.rs` function can't be called `execute` or have the command's own name: the
  generated wrapper defines both (two compile errors here; renamed to `spawn_and_wait` and
  `http_request`). Worth a line in §9.4.
- After renaming a function that another command of the same control uses, the first upsert
  fails until the dependent command is upserted too (its stale generated file is compiled first).
  Upsert both, dependent last.
- `automations/Cargo.lock` is gitignored, so transitive versions aren't pinned in the repo.
- Rust std targets installed with rustup for the cross checks: `x86_64-pc-windows-gnu`,
  `aarch64-apple-darwin`, `aarch64-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`.

## Next

The engine (session 1) dispatches `script` and `http` steps here (API above); the editor (session
4) uses `shells` for the shell picker, shows the `as_root` warning, live `step_output`, and the
local-network/peer notes.
