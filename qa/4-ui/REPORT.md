# Session 4 (UI): QA report

Branch `ui` in `/home/gm/Desktop/newbound/repositories/automations-wt/ui`, from `integration`
`0bf5e1c`. Instance `nb-auto-4` (HTTP 34204, `NEWBOUND_AUTOMATIONS_KEY_STORE=file`). Nothing pushed.

## What was built

The page is the main control's three facets (`automations.automations` html, css, js), built from
the approved mockup (`qa/4-ui/mockup.html`). Every class is `au-`; colours only through the kit's
tokens; untrusted text (names, descriptions, outputs, MCP tool data, peer names, errors) only ever
goes in through `textContent` (the page's `h()` builds every node; the only `innerHTML` is the app
icon, a constant).

| Phase | Commit | What |
|---|---|---|
| U0 | `03ec4bd` … `3f75d21` | the mockup, its review rounds, the dialog's own details switch |
| U1 | `ba08764` | page frame, tabs (hash routing), list, empty state, starters; helper commands |
| U2 | `09f177a` | the editor: top bar, When card, step cards, Add step menu, template picker, problems |
| U3 | `a5dcaf0` | step forms (command, script, HTTP, MCP, condition), dialog frame |
| U4 | `6f0bf2e` | Test run, Runs tab, run detail, live updates |
| U5 | `2236f72` | Credentials and Connections |
| U6 | `00dd8a4` | polish audit fixes |
| U7 | (this commit) | accessibility fixes, this report, screenshots |

### Helper commands added to `automations.automations` (all admin-only)

| Command | Kind | Why |
|---|---|---|
| `preview_schedule(trigger, updated, count)` | read-only | the next fire times, from the engine's own `next_fire`, so the preview and the real schedule can't disagree (`list` carries only one `next_run`). Unit tests. |
| `descriptions()` | read-only | each automation's description for the list (`list` has none). |
| `test_run(id, sample)` | **starts a run** | see Deviations. Unit tests. |

### The details switch

One switch, **Show details**, at the right of the titlebar: off by default, remembered in
localStorage `automations-showdetails` (unavailable storage reads as off), root class `au-details`.
On shows every `.au-hint` and every `.au-k` key (8 px after its label, on its baseline). Each dialog
has its own switch in its head: it starts in the page's state, changes only that dialog, and is
forgotten when the dialog closes.

## Tests (U6–U7)

Crate suite (`AUTOMATIONS_TEST_HOST=/home/gm/Desktop/nb-auto-host cargo test --release
--features=serde_support`): **133 passed, 0 failed, 2 ignored** (the 129 of `integration` plus the 4
new unit tests of `preview_schedule` and `test_run`; the 2 ignored are the real-keychain and peer
tests, as before).

All in a throwaway headless Chrome driven over the DevTools protocol (`cdp.py`, its own temporary
profile), signed in as the QA admin of nb-auto-4; checks are scripted in the page, not judged by
eye. Zero console errors and zero uncaught exceptions in every case below.

| Case | Result | Evidence |
|---|---|---|
| G01 non-admin → login | pass: the tester (group `testers`) lands on `/app/login.html`; `/automations/list` answers `UNAUTHORIZED: list` | `shots/G01-nonadmin.jpg` |
| G02 empty state, starters | pass: each starter opens a prefilled, unsaved editor (Nightly script / Schedule; Post to a chat / Webhook; Disk space check / Schedule, one script per machine) | `shots/G02-empty.jpg` |
| G03 create a schedule automation | pass: saved "every 2 hours" shows "Every 2 hours" and its next run in the list | `shots/G03-*.jpg` |
| G04 preview = engine | pass: after save the preview's first time equals the list's `next_run` to the second (before saving it counts from now, as a save would) | G03 output |
| G05 every step kind; disabled reason | pass: command, script, HTTP, MCP tool, condition added; with no servers MCP is `aria-disabled` with "No MCP servers yet. Add one in Connections." | `shots/G05-mcp-disabled.jpg` |
| G06 picker inserts at the caret | pass: `{{secret:pg_password}}` lands at the caret mid-URL; the field turns Newbound Mono | `shots/G06-picker.jpg` |
| G07 bad template | pass: two problems in the summary and on steps s1 and s2; a summary link focuses that step's name | `shots/G07-problems.jpg` |
| G08 webhook token | pass: 43-char token shown once after save; gone after a reload (the hint says so); Regenerate shows a new one | `shots/G08-token.jpg` |
| G09 shells per machine | pass with stubbed peers (QA hook): this machine `sh (default), bash, python`; nas-01 `bash (default), sh, python` + the root warning; pi-garage `sh (default), bash`, no warning | `shots/G09-peer-nas01.jpg` |
| G10 MCP form, fingerprint | pass: form from the schema (`count` optional, `message` required); a changed fingerprint shows "This tool changed on Fake tools…"; Save accepts the tool and the banner is gone after a reload | `shots/G10-fingerprint.jpg` |
| G11 live test run | pass: at 1.5 s step 1 Running with a "Live output" block; at 3.3 s the tail "tick 1 … tick 4"; at 6.8 s run OK, all steps OK, no reload | `shots/G11-live-*.jpg` |
| G12 failed step readable, secrets masked | pass: error block, Input shows `PW: ••••(pg_password)`; stdout shows `password is ••••` (masked, without the name: see Findings) | `shots/G12-secret-masked.jpg` |
| G13 Retry, Cancel, filters, Load more | pass: status filter "Failed" shows only failed; page size 3 (QA hook) → Load more → 6 rows; Retry opens the new run with "Retry of"; Cancel during the live run → Cancelled | `shots/G13-*.jpg` |
| G14 credentials | pass: add (eye shows the typed value), Replace value, delete; deleting `chat_hook` (in use) lists "Nightly backup step s3", then asks a second time; Cancel keeps it | `shots/G14-*.jpg` |
| G15 servers, text only | pass: stdio server added and connected, its tools listed; HTTP server added (fails, sentence shown), Reconnect; a server named `<img src=x onerror=window.__xss=1>` renders literally: no `img` in the page, the handler never ran | `shots/G15-servers.jpg` |
| G16 huge name and output | pass: a 5 000-char name is refused by save with a sentence and the editor layout holds; a 199-char name and 3 000-char description ellipsize in the list at 1440 and 375; a 2 MB step output arrives cut to 64 KB by the engine and shows in a 320 px scrolling block | `shots/G16-*.jpg` |
| G17 every view at 375 / 768 / 1440 (+ zoom 2), details off and on | pass: see "Polish audit" | `shots/audit/`, `shots/audit-zoom2/` |
| G18 keyboard only | pass: Enter on New automation opens the editor with the name focused; Add step menu by ↓ and Enter; Save by Enter; Test run by Enter opens the run panel with focus on ✕; Escape closes it and focus returns to Test run; a dialog keeps focus inside (Shift+Tab) and Escape returns focus to its button; ⋮ menus by keys, Escape closes | `shots/G18-keyboard.jpg` |

### Polish audit (00-COMMON §7)

20 states (list, ⋮ menu, empty, editor fully open with every Options open, Add step menu, template
picker, problems, webhook with token, event trigger, scripts on stubbed peers, command picker,
command form, HTTP form body, Runs, run detail, Credentials, Add credential, Connections with
tools, Add server local, Add server remote) × 375 / 768 / 1440 × details off / on, plus a 720 px
viewport (what 200 % browser zoom gives a 1440 window) and `document.body.style.zoom = 2` at
1440. Each state is a fresh page load. Checked in the page: no horizontal scroll; nothing outside
the window; no overlap between siblings in any row, bar, head or footer (pairwise rectangles);
text cells of a row on one baseline; every key exactly 8 px after its label and on its baseline;
no hint or key showing with details off; always-shown items never inside a hint; single-line
controls 34 px. Accessibility pass (details on, 1440): every control has a name; no positive
tabindex; every focusable control shows a ring.

Result, final code: all 120 states at 375 / 768 / 1440 (details off and on) and all 40 states at
720 px pass every check; the accessibility pass finds nothing. Under `body.style.zoom = 2` the page
itself passes; only the kit's `ui.popup` placement of dialogs and ⋮ menus lands off-screen (see
Findings). Screenshots: `shots/audit/<state>-<width>[-details].jpg`,
`shots/audit-zoom2/<state>-1440[-details]-z2.jpg`.

Fixed during the audit (before → after):
- 375 px, details on: "May fail without stopping the run" plus its key ran 22 px past the window →
  switch labels wrap (`shots/audit/edit-all-375-details.jpg`).
- 200 % zoom: list, runs and credentials grids overflowed (818 / 778 / 754 px in 720) → their
  wide columns shrink to ellipsis.
- The kit's titlebar and tabs painted over the run panel's head (the tabs bar is a flex item, so
  the kit's `z-index: 9` applies even though it is static) → page layers set explicitly.
- The run panel's ✕ / ← glyphs sat 3 px inside the content edge → pulled by their glyph inset.
- Labels pointed at template wrappers instead of their fields; the JSON and text bodies and the
  server environment pickers had no name; rows showed only the wash on focus → fixed.
- The save "unsaved changes" dot came on as soon as a form added empty defaults → compares a
  normalized record.
- Live updates redrew the run panel and dropped keyboard focus → focus kept.
- A 199-character name pushed its id key out of sight (details on) → the name ellipsizes and the key
  stays whole (list, runs, connections).

## Deviations

- **`test_run` starts a run** (the spec only anticipated read-only helpers). `run_now` and
  `engine.run` put sample data under `trigger.data`, so a webhook automation's `{{trigger.body}}`
  could never pass a test run. `test_run` is a thin wrapper like `run_now`: it places the sample
  where a real event or webhook puts it, and marks the trigger `test: true` (the run detail says
  "test run").
- **Container queries → media queries.** The mockup used `@container`; on the page a size
  container would become the containing block of the kit's fixed modals and trap them under its
  backdrop (the Peers panel hit the same). The page fills the window, so media queries give the
  same breakpoints.
- **Icons**: the kit's UI icons are drawn inline (same paths, `currentColor`). Terminal and command
  come from the Newbound icon set; plug (MCP) and branch (condition) are new. Nothing added to
  `data/app`.
- **Keys** are `.au-k`, not `.k` (00-COMMON §7 prefix rule).
- **"Running a command that needs admin rights"** opens a dialog with the "Privileged commands,
  safely" guidance from `docs/scripts.md`, because the repo's docs aren't served by Newbound.
- **Event trigger summary** in the list is the engine's text ("When camera fires motion_begin").
- **Last-run values in the template picker** come from the newest run of the automation (the list
  can't tell a test run apart).
- **Peers**: per the spec, no second instance; the machine picker, peer chip and per-machine shells
  were tested with stubbed `catalog.peers` and `scripts.shells` (QA hook, removed before commit).
- **Load more** was tested with the page size lowered to 3 by the QA hook (the real page size is 50).

## Findings for the parent (not changed here)

- **Script output masks without the name**: a secret in stdout appears as `••••`, not
  `••••(pg_password)` as §4.5 says (input and env are `••••(name)`). Nothing leaks. The masking is
  in `scripts.run` / the engine, not the page.
- **`body.style.zoom = 2`**: the kit's `ui.popup` places modals and menus with unzoomed
  coordinates, so under CSS zoom they land partly off-screen (Applications' ⚙ Settings dialog does
  the same). Real browser zoom (the 720 px pass) is fine. For Marc.
- **MCP connection errors are technical** (`Could not connect to QA remote: Send message error
  Transport [rmcp::…]`), from `mcp.connect`; the page shows them in full, wrapped.
- **Names are capped at 200 characters** by `save`, so the "5 000-char name" case is a refusal with
  a sentence, not a stored name.

## Platforms

| Platform | Status |
|---|---|
| Linux (this machine) | real: Chrome (headless, DevTools) and the built-in browser pane |
| NixOS | not tested; the page uses no platform paths (a JS/CSS page) |
| macOS | not tested; nothing OS-specific in the page (fonts fall back to the kit's stacks) |
| Windows | not tested; the disk-check starter's script (`df -h /`) is Unix-only, to be edited on a Windows machine |
| Raspberry Pi | not tested |

## Process issues

- The worktree guard blocks Edit/Write under `/home/gm/Desktop/newbound/`: pages are written in the
  scratchpad and pushed with `dev.code.patch_control_facet` over HTTP (the JS outgrew a
  command-line argument at ~128 KB, so the push goes through `nb.py`'s opener directly).
- The built-in pane can't save screenshot files and its captures are scaled, so screenshots come
  from a throwaway headless Chrome over the DevTools protocol (own temporary profile, never Alex's
  browser), signed in with a QA session cookie.
- A first audit run reused one page across states (hash navigation kept dialogs open) and reported
  nothing; every state is now a fresh page load, and the checker was proven by the overflow it
  then found.
