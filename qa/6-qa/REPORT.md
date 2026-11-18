# 6-QA report, part 1: backend (Phases 1–3)

Branch `qa` from `integration` `0bf5e1c`, worktree `automations-wt/qa`. Nothing pushed, no remote.
Part 2 (merge `ui` and the connectors, Q5, S4, S7, the alignment audit, docs) comes later.

| Commit | What |
|---|---|
| `74c4071` | `tests/qa_scenarios.rs` Q0, Q1, Q3, Q4, Q6 + `bug_f1`, `bug_f2`; `tests/qa_support/`; `fake_mcp --echo-v2-file` |
| `e8063a1` | `tests/qa_peers.rs` Q2 (namespace only) |
| `a835b4c` | `tests/qa_security.rs` S1, S2, S3, S5, S6; `qa/6-qa/s3_live_sweep.py` |

## How to run

```bash
cd automations
AUTOMATIONS_TEST_HOST=/home/gm/Desktop/nb-auto-host \
AUTOMATIONS_QA_REPOS=/path/to/newbound-agent \
  cargo test --release --features=serde_support
# the findings' reproductions (they fail until fixed)
AUTOMATIONS_TEST_HOST=... cargo test --release --features=serde_support --test qa_scenarios -- --ignored bug_
# Q2 and P01-P03 (Linux, loopback-only namespace)
unshare -rn sh -c 'ip link set lo up && AUTOMATIONS_TEST_HOST=... cargo test --offline --release \
  --features=serde_support --test qa_peers --test peers -- --ignored'
# S3 on a long-lived test instance + the history of both repos
python3 qa/6-qa/s3_live_sweep.py <instance dir> <automations repo> <newbound-agent repo>
```

`AUTOMATIONS_QA_REPOS` is optional (paths joined like `PATH`); without it S3's history check covers
this repo only.

## Results

**Baseline** (`integration` 0bf5e1c, before any QA change): 129 passed, 0 failed, 2 ignored (the real
keychain test, the peer test). In-store on `nb-auto-6a`: all 8 `test_*` commands `all_ok`,
95 checks (engine.test_templates 7, test_schedule 5, test_run 5, automations.test_records 8,
scripts.test_scripts 13, http.test_http 9, vault.test_vault 19, mcp.test_mcp 38).

**With QA tests:** 140 passed, 0 failed, 5 ignored (the 2 above, Q2, `bug_f1`, `bug_f2`).
In the namespace: Q2 and P01–P03 pass. `bug_f1` and `bug_f2` fail as expected.

| Case | Test | Result |
|---|---|---|
| Q0 | every in-store `test_*` found in the store (not a fixed list) | pass |
| Q1 | 2-second schedule → `sh` script writes a file, prints a vault secret from env → HTTP POST to a local fake chat webhook whose path is a second secret | pass, except the `(name)` in script masks: **F1** |
| Q2 | webhook on A → script step on B (ran in B's folder) → command step on A uses its stdout; B stops → next run fails in < 10 s with "peer-b is offline…", later step skipped | pass (namespace) |
| Q3 | event with a two-key `match`: only matching events run; other camera, other kind, missing key, list instead of string don't; extra keys fine; disabled stops it; same event name on another app never fires | pass |
| Q4 | MCP echo with templated args (types kept) + a secret; the tool's schema changes under the running server → "echo on … changed since this automation was saved…", later step skipped; refresh + save with the new fingerprint → ok | pass |
| Q6 | restart (kill) during a long script → run `failed` "Newbound stopped during this run.", end time set, hourly schedule re-armed for the same time, a 3 s schedule fires again | pass, except the orphan: **F2** |
| S1 | all 73 commands in the store: only `webhook`, `mcp_oauth_callback` have `anonymous`, the other 71 empty readers; each called as anonymous and as `tester` via `/app/exec`, main-control ones also via POST and GET `/automations/<cmd>` and the WebSocket → all `UNAUTHORIZED`; no file changed | pass |
| S2 | 12 bad values (`..`, `../x`, `a/b`, `a\b`, NUL, `.`, `../../<canary>`, `..\..\<canary>`, an absolute temp path, `%2F..`, trailing space, 5000 chars) into every id-taking param of 29 commands (incl. `scripts.run`'s `run_id`/`step_id`/`automation_id`, which name the `.log`) → refused; no new file outside `runtime/automations`; no canary file anywhere | pass (one note, O1) |
| S3 | one secret used in a script's env, stdout, stderr, its base64, a `when`, HTTP query/header/JSON, MCP args, a command's params, a failing script, a failing HTTP URL, a failing command's message, an `on_failure` chain and a webhook run → no plain/base64/base64url/URL-encoded form in any API answer, event or instance file (vault.json holds only ciphertext); repo histories never held `vault.*`, `accounts.properties`, `users/`, `runtime/automations/`, logs | pass |
| S3 live | `s3_live_sweep.py` on `nb-auto-6a` (instance folder with its links into this worktree's store, 1564 files) and the full history of `automations` (all branches) and `newbound-agent` (~172 MB of patches), stash and working trees | no hits |
| S5 | 7 refusal kinds (unknown id, wrong token, token off by one character, no token, non-webhook automation, GET not allowed, bad id) → byte-identical 404 status, headers (but `Date`) and body; 600 interleaved requests: medians unknown id 470 µs, wrong token 487 µs, off by one 487 µs | pass (O5) |
| S6 | `runtime/automations` 700, `vault.json` and `vault.key` 600 | pass |

Not done yet: Q5 (connector, session 5), S4 (`innerHTML`, session 4), S7 (README states the release
gate: **not yet**, I write it in Phase 5).

## Findings

**F1. Script output names no secret.** 00-COMMON §4.5 and 6-QA Q1 say masked values read
`••••(name)`. Script stdout/stderr, the step's `.log` and `step_output` events show a bare `••••`:
the engine passes the runner only the values (`engine/run.rs`, the `redact` array), and
`scripts::run::mask`/`Masker` mask with empty names. Step inputs (`env`, URLs, headers) do show
`••••(name)`. No value leaks; it's a spec mismatch. Repro: `bug_f1_script_output_names_the_masked_secret`.
Fix (session 1/2's code, not small enough to do here): pass `(name, value)` pairs to the runner
(e.g. `redact` as `[{name, value}]`, still accepting plain strings) and keep the names in `Masker`.

**F2. A script running when the instance stops is orphaned.** Each script gets its own process
group (so cancel can kill the tree). When the instance is killed, nothing kills that group, and boot
(`engine.init`) only marks the run failed. In Q6 the `sleep` children were still alive 15 s after the
restart. Repro: `bug_f2_restart_leaves_no_orphan_script` (it kills the group itself afterwards).
Session 3 noted the same for stdio MCP servers. Fix options for the owner: record the process group
(and its start time, to avoid pid reuse) in the run record and kill it at boot when it still matches;
Windows already has the Job Object. Not done here: it needs a design choice.

## Notes (not bugs)

- **O1.** `engine.on_timer` answers `{status: ok, data: {}}` to any automation id, bad ones included:
  a timer it doesn't know (in-memory lookup, no disk access) is a no-op by design. S2 accepts that.
- **O2.** `argv` is ignored unless `shell` is `none` (as 2-SCRIPTS says), silently. A step with
  `shell: sh` and an `argv` runs with no arguments; refusing it at save, or saying so, would be kinder.
  (My first Q2 draft fell into this.)
- **O3.** In-store `test_*` replies use two vocabularies: `level: ok|fail` (engine, records, vault, mcp)
  and `level: pass|…` (scripts, http). Both set `all_ok` correctly. Q0 accepts both.
- **O4.** The `automations.test` control (`echo`, `fail`, `sleep`, `big`, `flaky`, `ping`) ships in the
  library. Admin-only, but `big` allocates on request and `ping` fires events. Worth a decision before
  release (keep, or leave out of published builds).
- **O5.** An unknown webhook id answers ~17 µs faster than a real id with a wrong token (no record
  read, no SHA-256). The compare itself is constant-time; over a network that gap is noise, and ids are
  random. S5's threshold is 1 ms.
- **O6.** The copied app files `src/html/automations/index.{js,css}` are mode 775 on test instances (the
  executable bit comes along from the copy); harmless inside the 700 folder.

## Platforms

| | Result |
|---|---|
| Linux (this machine) | real: everything above |
| NixOS | not tested (the tests use no fixed paths; `sh` from `PATH`) |
| macOS | not tested; Q6/S6/bug_f2 are `#[cfg(unix)]` and should run there; Q2 needs Linux `unshare` |
| Windows | not tested; Q6, S6, bug_f2 are Unix-only (Job Objects and ACLs need real hardware) |
| Raspberry Pi | not tested (flowlang 0.3.47 doesn't build for 32-bit, session 2's finding) |

## Process issues

- Q2 ran with `cargo test --offline` inside `unshare -rn` after building outside it (`--no-run`).
- `nb-auto-6b` was not made as a long-lived folder: the peer scenario boots both instances inside the
  namespace through the harness (as session 1's `peers.rs` does), which is the only way §9.8 allows.
  I'll make a long-lived pair in a namespace for the UI half if the peer picker needs one.
- Instances: `nb-auto-6a` (34206, `NEWBOUND_AUTOMATIONS_KEY_STORE=file`) is running; it holds one
  automation ("S3 live sweep") with its run, and no secrets.
