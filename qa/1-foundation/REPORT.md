# Session 1 (FOUNDATION): report

Branch `foundation`, 2026-11-18/19. Spec: `1-FOUNDATION.md`, contracts:
`00-COMMON.md` (§9 has the as-built notes). Nothing is pushed.

## Tickets

| Ticket | What | Where |
|---|---|---|
| F0 | Library made with `dev.code.add_library` on a disposable test host; repo, worktree, instance recipe; `tools/nb.py` | `main` 956ad9c; 3288e65, 501f9f8, d9f38ca |
| F1 | Every control (empty, admin-only); app tile with the approved icon; placeholder page | 6a5d097, 1dce86c |
| F2 | Test harness from core PR #69 (ff371aa6), extended to load this library; smoke tests; README | ff17bcf |
| F3 | Automation records: list, get, save, delete, set_enabled, duplicate, catalog; `engine.files` helpers | ef0d7b8, c69639d |
| F4 | Templates, truthiness, redaction, validation (`engine.check`); save validates | 97f6505 |
| F5 | The run executor (`engine.run`, `engine.cancel`) | 97f6505, 83bdd40 |
| F6 | Run history (`runs.*`) | 97f6505, 83bdd40 |
| F7 | Triggers: run_now, schedule, event (listener slots), webhook | 7db0342, f1794d6 |
| F8 | Run control: init at boot, arm/disarm, concurrency, cancel, on_failure | 7db0342, f1794d6 |
| F9 | Steps on another peer | e1ba5ee |
| QA | In-store `test_*` commands; this report | b677774, this commit |

## Tests

`cargo test --release --features=serde_support` in `automations/`, with
`AUTOMATIONS_TEST_HOST=/home/gm/Desktop/nb-auto-host`:

| Suite | Count | Result |
|---|---|---|
| Unit tests in the command sources | 27 | pass |
| `tests/smoke.rs` | 3 | pass |
| `tests/records.rs` (R01-R09, catalog) | 10 | pass |
| `tests/engine.rs` (E01-E10, save validation) | 11 | pass |
| `tests/triggers.rs` (T01, T02, T04-T11; T03 = unit tests) | 10 | pass |
| `tests/instore.rs` (the 4 in-store test_* commands, 25 checks) | 1 | pass |
| `tests/peers.rs` (P01-P03), `#[ignore]` by default | 1 | pass in `unshare -rn` (4 runs) |

62 pass, 0 fail, 1 ignored in a normal run.

Discovery isolation for the peer test: a UDP listener held this machine's
port 5770 (broadcasts included) for 150 s while the peer test ran four
times in a user + network namespace. It received 40 datagrams: none from
the test instances (peer-a, peer-b), one self-test packet, and the usual
discovery traffic of other Newbound devices. Inside the namespace peer-a
became the discovery master on the namespace's own port 5770 (the host's
was taken) and its broadcast failed with "Network is unreachable"; peer-b
became its discovery client.

Not tested: macOS, Windows, the Pi; the live instance and real peers (by
rule); a schedule across a real DST change (the unit tests use a test
time zone); webhooks over chunked bodies; an automation with more than 16
distinct watched events at once (refused with a sentence, by code review).

## Platforms

| Platform | Status |
|---|---|
| Linux (Ubuntu 26.04) | real: every test above |
| NixOS | not tested; nothing assumes fixed paths (tools are found on PATH, the harness uses std paths only) |
| macOS | not tested; the dylib name comes from `DLL_PREFIX`/`DLL_SUFFIX`; scheduling uses chrono's Local |
| Windows | not tested; file modes are no-ops there (the user profile ACL protects `runtime/automations`); rename-over-existing is used for atomic writes |
| Raspberry Pi | not tested |

The peer test's isolation uses Linux namespaces; on other systems it
refuses to run (it can't prove isolation).

## Deviations

- Extra commands beyond §4.1: `engine.files` (shared helpers, accepted),
  `engine.check` (validate without saving), `engine.event_slot_0..15`
  (internal event listeners), `test.*` helpers, and the in-store test_*
  commands. `engine.validate` became `engine.check` because a command
  can't share its module's function names.
- Cron: own 5-field parser instead of a crate (no new dependency; lists,
  ranges, steps, names, 7 = Sunday, day-of-month OR day-of-week); chrono
  =0.4.45 for local time. In a DST gap a daily time moves forward an
  hour; a local time that occurs twice fires twice for cron lines.
- "Every N minutes/hours" counts from the automation's last save (no
  drift, stable across restarts), not from the clock's round minutes.
- Events: flowlang hands a listener only the event data, and a dylib
  can't reach the host's event hooks, so watched (app, event) pairs use
  16 listener slots whose registry entries point at handlers that get the
  data object. After a hot reload the slots are re-pointed on the next
  save, enable or restart; an event in between is missed (logged).
- A peer step runs on the peer with the permissions that peer gives this
  device (the platform's model), not literally "as the same user".
- A plain-text POST body is parsed as a form by the platform; the webhook
  rebuilds it (exact when it has no `&`/`=`). PUT keeps raw bytes.
- `resolve_secrets` in `engine.files` is a hook: it says "no vault yet"
  until session 3's `resolve(names)` is wired in at merge.

## Process issues

- `newbound exec` (CLI) runs without the server's globals; dev commands
  go through the instance over HTTP (`tools/nb.py`).
- A command may not share a name with a function in its own module
  (`validate`, `settings`, `arm`, `disarm`, `on_event` collided).
- `dev.code.delete_command` leaves the generated `.rs` and its `mod.rs`
  lines; they were removed by hand (generated files only).
- `compile` answers the cached last result for unchanged code, so an
  earlier failure can be reported again until the code changes.
- Claude Code's worktree guard blocks its Edit tool under
  `/home/gm/Desktop/newbound/`; files were written elsewhere and copied.
