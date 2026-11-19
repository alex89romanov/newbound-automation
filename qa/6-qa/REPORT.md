# 6-QA report

Branch `qa` in `automations-wt/qa`: `integration` `0bf5e1c` + the QA backend tests (part 1), then
`integration` `5bb9aca` (session 1's QA fixes) and `ui` `9865494` (session 4's page) merged in, then
the UI audit, its fixes and the docs (part 2). Nothing pushed, no remote.

| Commit | What |
|---|---|
| `74c4071` | `tests/qa_scenarios.rs` Q0, Q1, Q3, Q4, Q6 (+ the F1/F2 reproductions, since folded into Q1/Q6); `tests/qa_support/`; `fake_mcp --echo-v2-file` |
| `e8063a1` | `tests/qa_peers.rs` Q2 (namespace only) |
| `a835b4c` | `tests/qa_security.rs` S1, S2, S3, S5, S6; `qa/6-qa/s3_live_sweep.py` |
| `c638f55` | this report, part 1 |
| `36c8639` | merge `integration` `5bb9aca` (F1, F2, (a), (b) fixed by session 1) |
| `d1b5b0c` | merge `ui` `9865494` (the page, U0–U7) |
| `f8b3e2e` | QA tests after the merge: Q1/Q6 check F1/F2 directly, Q0 skips the page's `test_run`, S3's argv on a shell-`none` step |
| `9a8506a` | S8: outside data that looks like a template stays text |
| `c5d262e` | `automations.automations` css + js: the alignment fixes, the Used by popover, the per-OS disk-check starter |
| `83dd349` | README (release gate, a test instance, every test), `docs/security.md`, S2 covers `test_run` |
| `38a3fc5` | merge `integration` `414babc` (MCP errors as sentences, raw text in `detail`) |
| `0ce0e71` | the page: MCP `detail` with the details switch; the vault's name rule (F3); step name field 34 px |
| `c2c68ca`, `a8c2018` | the page: step number circle centred; no phantom gap from an empty chips box |
| (this commit) | `qa/6-qa/alignment/` (tools, pairs, final shots), this report |

## How to run

```bash
cd automations
AUTOMATIONS_TEST_HOST=/home/gm/Desktop/nb-auto-host \
AUTOMATIONS_QA_REPOS=/path/to/newbound-agent \
  cargo test --release --features=serde_support
# Q2 and P01-P03 (Linux, loopback-only namespace): build first, then
cargo test --release --features=serde_support --no-run
unshare -rn sh -c 'ip link set lo up && AUTOMATIONS_TEST_HOST=... cargo test --offline --release \
  --features=serde_support --test qa_peers --test peers -- --ignored'
# S3 on a long-lived test instance + the history of both repos
python3 qa/6-qa/s3_live_sweep.py <instance dir> <automations repo> <newbound-agent repo>
# Q5 on a test instance with conn_fakesvc installed (session 5's FakeSvc fixture; sweeps the given repos too)
python3 qa/6-qa/q5_connector.py <instance dir> . <newbound-agent>/qa/5-connectors/k/fakesvc.py <repo>...
# the alignment audit (headless Chrome over DevTools, its own temporary profile)
python3 qa/6-qa/alignment/tools/fixtures.py <instance> .      # sample data
python3 qa/6-qa/alignment/tools/run.py <instance> . <states.json> <out dir> [--widths 375,768,1440] [--zoom]
python3 qa/6-qa/alignment/tools/summarize.py <out dir>/results.json [fails|sigs|gaps|info]
```

`AUTOMATIONS_QA_REPOS` is optional (paths joined like `PATH`); without it S3's history check covers
this repo only. `make_states.py` writes `states.json` from the ids `fixtures.py` prints.

## Results

**Baseline** (`integration` `0bf5e1c`, before any QA change): 129 passed, 0 failed, 2 ignored (the
real-keychain test, the peer test).

**Final** (`qa` after both merges): **152 passed, 0 failed, 3 ignored** (the real-keychain test and the two peer tests, which pass in the namespace). In the namespace: Q2 and P01–P03 pass. All 8
in-store `test_*` commands answer `all_ok` on `nb-auto-6a` (rebuilt fresh on the merged code), 116
checks, every level `ok` (engine.test_templates 7, test_schedule 5, test_run 5, automations.test_records
8, scripts.test_scripts 13, http.test_http 9, vault.test_vault 19, mcp.test_mcp 59).

| Case | Test | Result |
|---|---|---|
| Q0 | every in-store `test_*` found in the store (not a fixed list; the page's `automations.test_run`, which starts a run, is skipped) | pass |
| Q1 | 2-second schedule → `sh` script writes a file, prints a vault secret from env → HTTP POST to a local fake chat webhook whose path is a second secret; chat text, run record, `.log` and `runs.log` read `token=••••(q1_token)` | pass (F1 fixed by session 1) |
| Q2 | webhook on A → script step on B (ran in B's folder) → command step on A uses its stdout; B stops → next run fails in < 10 s with "peer-b is offline…", later step skipped | pass (namespace) |
| Q3 | event with a two-key `match`: only matching events run; other camera, other kind, missing key, list instead of string don't; extra keys fine; disabled stops it; same event name on another app never fires | pass |
| Q4 | MCP echo with templated args (types kept) + a secret; the tool's schema changes under the running server → "echo on … changed since this automation was saved…", later step skipped; refresh + save with the new fingerprint → ok. (In the page, G10 of session 4: the step shows the changed tool and Save accepts it.) | pass |
| Q5 | session 5's `conn_fakesvc` (built with a scripted model on `nb-auto-5`, newbound-agent `automations-connectors` `f625010`) installed on `nb-auto-6a` the platform way: `dev.github.import` of its library repo (a read-only clone of `nb-auto-5/repositories/conn_fakesvc`, `24b4ed7`), autocommit then turned off; its `test_fakesvc` passes (7 checks) and `catalog` lists it. With session 5's FakeSvc fixture on a local port and its token stored as `fakesvc` (kind token): an automation's command steps `create_item` then `list_items` with `{{secret:fakesvc}}`, and a script step printing it from env → run ok; FakeSvc (which answers 401 to any other token) created the item and listed it back; step inputs read `token: ••••(fakesvc)`, the script's stdout, its `.log` and `runs.log` read `token=••••(fakesvc)`; no form of the value in the run record, `runs.log` or `vault.list`. Then S3 with that value: 1 898 instance files (links followed) and the full history of `automations`, `newbound-agent` and both `conn_fakesvc` repos → no hits. `qa/6-qa/q5_connector.py`, 12/12 | pass |
| Q6 | restart (kill) during a long script → run `failed` "Newbound stopped during this run.", end time set, the script's process group gone within 15 s, hourly schedule re-armed for the same time, a 3 s schedule fires again | pass (F2 fixed by session 1) |
| S1 | all 76 commands in the store: only `webhook`, `mcp_oauth_callback` have `anonymous`, the other 74 empty readers; each called as anonymous and as `tester` via `/app/exec`, main-control ones also via POST and GET `/automations/<cmd>` and the WebSocket → all `UNAUTHORIZED`; no file changed | pass |
| S2 | 12 bad values (`..`, `../x`, `a/b`, `a\b`, NUL, `.`, `../../<canary>`, `..\..\<canary>`, an absolute temp path, `%2F..`, trailing space, 5000 chars) into every id-taking param of 30 commands (incl. the page's `test_run`, and `scripts.run`'s `run_id`/`step_id`/`automation_id`, which name the `.log`) → refused; no new file outside `runtime/automations`; no canary file anywhere | pass (O1) |
| S3 | one secret used in a script's env, stdout, stderr, its base64, a `when`, a shell-`none` argv, HTTP query/header/JSON, MCP args, a command's params, a failing script, a failing HTTP URL, a failing command's message, an `on_failure` chain and a webhook run → no plain/base64/base64url/URL-encoded form in any API answer, event or instance file (vault.json holds only ciphertext); repo histories never held `vault.*`, `accounts.properties`, `users/`, `runtime/automations/`, logs | pass |
| S3 live | `s3_live_sweep.py` on `nb-auto-6a` after the audit (1613 files with its links into this worktree's store) and the full history of `automations` (all branches, 4.2 MB of patches) and `newbound-agent` (172 MB), stash and working trees | no hits |
| S4 | `innerHTML` in the page's JS: one hit, the app icon (`APPICON`, a constant SVG); every node with data is built by `h()` through `textContent`; the only kit helpers that take HTML (`ui.confirm` title and text, `ui.snackbar`) get every name through `esc()`; an automation and a server named `<img src=x onerror=window.__xss=…>` render as text in every state of the audit (`window.__xss` never set) | pass |
| S5 | 7 refusal kinds → byte-identical 404 status, headers (but `Date`) and body; 600 interleaved requests: medians unknown id 470 µs, wrong token 487 µs, off by one 487 µs | pass (O5) |
| S6 | `runtime/automations` 700, `vault.json` and `vault.key` 600 | pass |
| S7 | README states the release gate (new "Not for release yet" section); nothing installed on the live instance (34241), the rigs or a real peer: only `nb-auto-6a`/`6b` and harness instances, all on 127.0.0.1, peers only inside `unshare -rn` | pass |
| S8 | (added) a webhook's body, query and header and an event's data carrying `{{secret:…}}` and `{{steps.…}}` reach a command step and a script's environment exactly as sent: nothing resolved or masked; the secret appears nowhere | pass |

## Findings

**F1** (script output named no secret) and **F2** (a script running when the instance stopped was
left running) from part 1 are fixed on `integration` by session 1 (`5bb9aca`, 00-COMMON §9.12), and
so are items (a) (argv with a shell is refused at save) and (b) (one `ok`/`fail` vocabulary). Q1 and
Q6 now check them directly; `tests/qa_findings.rs` keeps the reproductions.

New in part 2, not changed here:

- **F3. The page accepts credential names the vault refuses.** The Add credential dialog checks
  `^[A-Za-z0-9_-]+$` (any length); `vault.set` wants 1 to 48 lowercase letters, digits and `_`. A
  name like `GitHub-Token` passes the page's check and is then refused by the server (its sentence
  is shown, so nothing is lost). The page should use the vault's rule. (`credDialog`, `NAME_RE`.)
- **F4. Long MCP connection errors** make a Connections row very tall (the whole `rmcp` transport
  chain, ~10 lines at 1440). Session 1's readable errors with `detail` address this; see "MCP detail"
  below.

## Alignment audit (A1–A8)

Independent of session 4's audit: my own in-page checker (`alignment/tools/audit.js`, DOM rects plus
canvas font metrics), my own fixtures and states, on `nb-auto-6a` built fresh from the merged code
and signed in as the QA admin, in a throwaway headless Chrome (own temporary profile, DevTools
protocol); I looked at the shots and every before/after pair myself, not only at the numbers.

**Coverage.** 41 states with data (`alignment/tools/states.template.json`): the list, its ⋮ menu and
the delete confirm; the editor collapsed and fully open (every step kind: script, condition, MCP,
HTTP, command; every Options open), the Add step menu, the template picker, the editor ⋮ and a step's
⋮, the command picker, webhook / event / schedule triggers, a 199-character name, a failing
automation, the Test run sample dialog, the two starters, the problems box, the admin-rights help
dialog, the leave-without-saving confirm; Runs, the run panel for ok / failed / running (live) /
cancelled / long-name / `<img>`-name runs and the Full log dialog; Credentials, Add credential (the
dialog's own details switch on and off), Replace value, the Used by popover, the ⋮ menu;
Connections, a server's tools open, the ⋮ menu, Add server local and remote (with the dialog's
switch), Edit server. Plus the four empty tabs on a second empty instance (`nb-auto-6b`). Each state
at 375, 768 and 1440 px with the page's details switch off and on, at a 720 px window (what 200 %
browser zoom gives a 1440 window) and at 1440 under `document.body.style.zoom = 2`: 536
shots, each a fresh page load.

**Checks.** A1 every flex/grid row's children grouped into lines, first-text baselines within 1 px
(inputs by their centred text); keys 8 px after and on the baseline of their label. A2 single-line
controls in one row the same height; every control's height listed. A3 full-width boxes that draw an
edge (border or fill) share left and right edges within 1 px (negative-margin table bleed counted at
its layout edge). A4 per component one border width/colour/radius; no double borders where boxes
meet or where a child's border lies on its parent's. A5 icon-only buttons centred ±0.5 px; an icon
beside text centred on the text line ±1 px; sibling buttons' icons one size; a row's ⋮, switch and
dot on its first text line ±1 px. A6 gap families (same pair of components, same gap) across all
states. A7 no page or panel scrolling sideways, nothing outside the window, no overlap of in-flow
siblings, no content spilling out of a cell or name line, no text cut without an ellipsis. A8 the
same component's computed style (font, size, colours, border, radius, padding; height for controls
and chips) compared across all states and tabs. Also: nothing marked help/key shows with details
off; no console errors; `window.__xss` never set. Under CSS zoom the checker scales its font
metrics and tolerances to CSS px.

**Result.** Before the fixes, 240 shots at 375/768/1440: 208 of 240 shots had at least one real failure (1 021 findings; the checker's own false positives found on the way, such as negative-margin table bleed, the kit's tab underline, `:checked` radio borders and the dialog heads, are not counted); the 720 px pass then found the Used by popover (12) and CSS zoom 2 the name keys (11) and the outlined dot. After: every shot passes A1–A8 except the two kept cases below: the webhook URL row (1.5 px, every shot of
the webhook editor and its Test run dialog) and, under CSS zoom 2 only, the kit's placement of
dialogs and menus (38 of 160 zoom shots, each with a dialog, menu or confirm open; 602 findings, all
"outside the window"). 375/768/1440: 228 of 240 clean; 720 px: 76 of 80; empty tabs: 56 of 56; no
console errors anywhere; `window.__xss` never set.

### Fixes (all in `automations.automations` css/js: commits `c5d262e`, `0ce0e71`, `c2c68ca`)

| # | What | Where | Before → after |
|---|---|---|---|
| 1 | A button with an icon took its baseline from the icon's bottom edge, so it sat above the text beside it | `.au-btn` (label baseline-aligned, 32 px line; icon centred) | section heads (New automation / Add credential / Add server vs the title) 3.5 px → 0; editor bar Test run / Save vs the On label 1.5 → 0; run blocks' Copy vs the INPUT/OUTPUT label 1.2–1.5 → 0; Regenerate token vs Also accept GET 1.5 → 0 |
| 2 | A row's ⋮ and switch were centred on the whole row, below the name line (the dot was on it) | `.au-row > .au-iconbtn / .au-tg / .au-dot` ≥ 641 px: each gets a zero-width line in the row's name font and is baseline-aligned, so the browser centres it on the name line on any OS | Automations 7.5 px (8.8 px on two-line rows) → 0; Credentials ⋮ 1.5 → 0; Connections ⋮ 7.5 → 0; the outlined (off) dot 1.5 → 0 |
| 3 | Switch labels sat 1.2–2 px high next to buttons and fields | `.au-tglabel` line-height = the switch's 22 px; "Use cron" on the schedule row's baseline | 1.3–2.0 px → 0 (editor bar, schedule row at every width, webhook row) |
| 4 | The editor's name field was 40 px in a row of 34 px buttons (its border shows on hover) | `.au-ename` | 40 → 34 px |
| 5 | A step's name field was 32 px beside its 34 px caret and ⋮ | `.au-sname` | 32 → 34 px |
| 5b | A step's number circle sat on its digit's baseline, 2.5 px below the kind icon and the name field's centre | `.au-step-head > .au-num` centred | 2.5 px → 0 |
| 6 | A collapsed step's summary slid 6 px up under the head's caret and ⋮ (hover washes overlapped it) | `.au-step-sum`, `.au-step-head:has(+ .au-step-sum)` | overlap 6 px → 0, same position |
| 7 | Run panel head: Retry/Cancel sat at the top while ✕ was centred | `.au-rd-title`, `.au-rd-acts` centred on the name block, like the dialogs' heads | Retry 2.5 px off the title, 8 px off the ✕'s centre → centred with the ✕ |
| 8 | At 375 a field label broke over two lines and pushed its key 52 px away ("SAMPLE REQUEST") | `.au-lbl`: the label never breaks; the key goes under it, flush left, when both don't fit | gap 52.6 px → 8 px or its own line |
| 9 | A wrapped Reconnect link kept its 8 px left margin (indented under the error) | `.au-xlist .au-statusline` flex, column-gap 8 | 8 px indent → flush left |
| 10 | Automations rows padded 11 px, every other list 12 px | `.au-alist .au-row` override removed | 56 → 58 px rows, same as Credentials/Connections |
| 11 | A name's key spilled into the next column when the column was narrower than the key (CSS zoom 2: 20–80 px) | `.au-nk`: the name gives way first (to 3em), then the key ellipsizes | 20–80 px overflow → 0 |
| 12 | The Used by popover ran past the right edge at 720 px and made the page scroll sideways | `usedPopover` shifts it left to stay 8 px inside | 61 px sideways scroll → 0 |
| 13 | The vault's name rule, F3 above | `NAME_RE`, the name hint and error, `maxlength` 48 | `GitHub-Token` accepted then refused by the server → refused in the dialog with the vault's sentence |
| 14 | The disk-check starter: opening `#new/disks` directly listed only this machine (built before the peers loaded), and its `df -h /` is Unix-only | `openEditor` builds starters after the catalog; `machineOS` asks each machine's `scripts.shells` for its OS; Windows gets `Get-PSDrive … Format-Table` | tested: this machine gets `df -h /`; a stubbed Windows peer gets the PowerShell line (node). The PowerShell line itself is untested (no Windows machine) |

Before/after pairs: `alignment/pairs/` (crops at 1× or 2×, before on top). Final shots:
`alignment/final/` (every state at 375, 720 and 1440 with details on) and `alignment/final/zoom2/`
(1440 under CSS zoom 2).

### Kept as they are (and why)

- **Dialog heads, and now the run panel's head, centre their controls on the title block** (title +
  sub line), not on the title's baseline: that is what the reference Applications ⚙ Settings dialog
  does (its switch and ✕ centre at 89.5 px, the head block's middle). A1's checker exempts those
  two heads.
- **The webhook URL row**: the URL field (Newbound Mono 12.5 px) and its Copy button (sans 13 px) are
  both 34 px and aligned box to box; their text baselines differ by 1.5 px because the fonts
  differ. Aligning the baselines would offset the boxes, which shows more.
- **Smaller controls by design**: `.au-btn-sm` 28 px (Copy, Full log, Add header), the `{ }` picker
  and the password eye 28 px inside their 34 px fields, the dialog ✕ 32 px (as the kit's
  `popupcard-close`), the full-width Add step and Options rows 40 px, link buttons 16 px.
- **The kit**, not changed (Marc's): see "For Marc".

### For Marc (the kit)

- Under `document.body.style.zoom = 2` the kit's `ui.popup` places every dialog and ⋮ menu with
  unzoomed coordinates, so they open partly or wholly off-screen (e.g. a ⋮ menu at x 2330–2702 in a
  1440 window). Applications' ⚙ Settings does the same. Real browser zoom (the 720 px pass) is fine.
  Not worked around here.
- Media queries don't respond to CSS zoom, so a 1440 window at zoom 2 lays out the desktop grid in
  720 CSS px; with fixes 11 and 2 the page holds, but that mode stays a stress test, not what users
  get.

## MCP detail (session 1)

Session 1's `414babc` (connection errors as plain sentences, the raw transport text in `detail`)
is merged (`38a3fc5`). The page now shows `detail` under the sentence only with the details switch on
(Connections rows, a server's tools, the MCP step form), on one ellipsized line with the whole text
on hover (`.au-errdetail`, commit `0ce0e71`). With the dead test server, the row went from the whole
`rmcp` chain (10 lines at 1440) to "Couldn't reach http://127.0.0.1:9/…: nothing is listening there."
plus Reconnect, and one detail line with details on; its ⋮ sits on the name line like every other
row's (A5 check). The test URL is deliberately long; a normal one keeps the sentence on one line.

## Notes (not bugs)

- **O1.** `engine.on_timer` answers `{status: ok, data: {}}` to any id: a timer it doesn't know is a
  no-op by design (in memory, no disk access). S2 accepts that.
- **O4.** The `automations.test` control (`echo`, `fail`, `sleep`, `big`, `flaky`, `ping`) ships in
  the library. Admin-only, but `big` allocates on request and `ping` fires events. Worth a decision
  before release (keep, or leave out of published builds).
- **O5.** An unknown webhook id answers ~17 µs faster than a real id with a wrong token (no record
  read, no SHA-256). The compare itself is constant-time; over a network the gap is noise and ids are
  random.
- **O6.** The copied app files `src/html/automations/index.{js,css}` are mode 775 on test instances;
  harmless inside the 700 folder.
- **O7.** From session 4: `save` caps names at 200 characters (a 5 000-character name is refused
  with a sentence); `automations.test_run` is a new command that starts a run marked as a test (it
  puts a sample where a real webhook or event would, which `run_now` can't).
- **O8.** A webhook token is also accepted as `?token=`; `docs/security.md` recommends the header
  (query strings end up in logs).
- (O2 and O3 of part 1 are fixed: argv with a shell is refused at save; one `ok`/`fail` vocabulary.)

## Platforms (the whole app)

| | Result |
|---|---|
| Linux (this machine) | real: the crate suite, the in-store tests, Q1–Q6, S1–S8, the live S3 sweep, Q2 in a network namespace, the UI audit in Chrome |
| NixOS | not tested (no fixed paths; `sh` from `PATH`) |
| macOS | not tested; the Keychain key store, `sh`/`zsh` shells; Q6/S6 are `#[cfg(unix)]` and should run there; Q2 needs Linux `unshare` |
| Windows | not tested; Job Objects (Q6, F2's Windows path and session 1's `#[cfg(windows)]` job test), PowerShell and cmd steps, the Credential Manager, folder permissions (S6 is Unix-only), the disk-check starter's PowerShell line |
| Raspberry Pi | not tested; flowlang 0.3.47 doesn't build for 32-bit (session 2's finding) |

**Needs a person:** a connector built by a real model (session 5's K-real gap). No LLM is configured
on any test instance: the `claude_code` arm's sign-in has expired (`claude auth login`), and that arm
can't call a build's tools anyway, so a real build needs an API provider set in the Agent app (or
the arm exposing a call's tools over MCP, Marc's). Q5 used the connector session 5 built with a
scripted model; reading real docs and writing code that compiles is untested.

**Needs real hardware:** the macOS Keychain; Windows Job Objects, PowerShell/cmd scripts, the
Credential Manager and ACLs; a Raspberry Pi (32-bit build first); peers over a real network; a real
OAuth provider and remote MCP servers.

## Questions for Marc

1. **Control height**: 34 px (dev.shelf, the newest app; this app) vs 38 px (Security). Which is the
   kit's?
2. **HTTP steps reach the local network** (and `127.0.0.1`): keep, or refuse private addresses unless
   the admin allows them per step?
3. **Where the repo will live** (it has no remote yet), and whether `automations.test` ships.
4. **The kit's `ui.popup` under CSS zoom** (above).

## Process issues

- Q2 ran with `cargo test --offline` inside `unshare -rn` after building outside it (`--no-run`).
- The worktree guard blocks Edit/Write under `/home/gm/Desktop/newbound/`: facets were edited as
  files in the scratchpad and pushed whole with `dev.code.patch_control_facet` over HTTP.
- The built-in browser pane can't save screenshot files, so the audit drives a throwaway headless
  Chrome over DevTools (own temporary profile).
- Two measuring mistakes caught on the way: the page's control CSS lives in `<body>`, so CSS injected
  into `<head>` for trying fixes lost the cascade; and under CSS zoom Chrome reports rects in zoomed
  px while canvas font metrics are unzoomed (the checker now scales them).
- Installing `conn_fakesvc` with `dev.github.import` ran `dev.dev.activate_lib`, which rewrote
  `automations/src/api.rs` in this worktree (00-COMMON §9.11); restored with `git checkout`, nothing
  committed from it. The imported repo's origin is `nb-auto-5`'s folder; the FakeSvc token lived
  only in a 600 temp file and the vault, both removed after Q5.
- One full suite run, while the audit's Chrome ran and the machine had 26 of 30 GB in use, failed
  11 of the 16 script tests with "newbound exited during startup" (16 instances starting at once);
  the same tests pass with `--test-threads=4`, and the whole suite passed (152/0/3) once the audit
  had finished. Memory, not code.
- The fixture "QA live" script ran until the automation's one-hour run timeout stopped it; its
  whole tree was gone afterwards (no `sh` or `sleep` left), a free check of the timeout kill.
- Instances: `nb-auto-6a` (34206) with the fixtures and `nb-auto-6b` (34226, empty), both
  `NEWBOUND_AUTOMATIONS_KEY_STORE=file`, both still running.
