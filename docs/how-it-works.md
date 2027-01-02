# How Automations works

Automations is one library, `automations`, with a Rust crate (`automations/`, an FFI dylib) behind its commands. An automation is a JSON record: a trigger, a list of steps, and a few options. A trigger calls `engine.run.start_run`, which writes a run record and runs the steps in order on their own thread. Each step goes to the command that does its kind of work: any Newbound command, `scripts.run`, `http.request`, `mcp.call`, or, for a step with `peer`, the same command on another device through `peer.service.exec`. Values move between steps as `{{…}}` templates, resolved just before each step. Secrets come from the library's own vault and are masked in everything stored or sent back.

Two companion pages cover the parts with the most detail: [scripts.md](scripts.md) (script and HTTP steps, shells per OS, privileged commands) and [security.md](security.md) (who can call what, the vault, webhooks, what wasn't tested). This page doesn't repeat them.

## Parts

| Control | What it is |
|---|---|
| `automations.automations` | The page (`/automations/`) and the record commands: `save`, `list`, `get`, `set_enabled`, `duplicate`, `delete`, `run_now`, `test_run`, `describe`, `descriptions`, `catalog`, `preview_schedule`, plus the two anonymous doors `webhook` and `mcp_oauth_callback` |
| `automations.engine` | Runs and triggers: `run`, `cancel`, `check` (validation), `arm`, `disarm`, `on_timer`, `on_event`, `event_slot_0` … `event_slot_15`, `files`, `init` (the library's boot timer) |
| `automations.runs` | Run history: `list`, `get`, `log`, `retry`, `delete`, `prune`, `settings` |
| `automations.scripts` | `run`, `shells`, `cancel` |
| `automations.http` | `request` |
| `automations.mcp` | `servers`, `add_server`, `remove_server`, `connect`, `tools`, `call`, `oauth_start`, `client` |
| `automations.vault` | `set`, `list`, `delete`, `used_by`, `core` |
| `automations.actions` | The ready-made steps: `zip`, `browse`, `disks`, `check_site`, `peer_online` |
| `automations.test` | `echo`, `fail`, `sleep`, `big`, `flaky`, `ping`: helpers for the tests. They ship in the library |

Each control with logic also has an in-store `test_*` command (`engine.test_templates`, `engine.test_schedule`, `engine.test_run`, `automations.test_records`, `scripts.test_scripts`, `http.test_http`, `vault.test_vault`, `mcp.test_mcp`, `actions.test_actions`).

| The page does | With |
|---|---|
| Call any command | `../app/exec` with the command's store id, read once from its control. On another device: `../peer/remote/<peer>/app/exec` (shells, folder browsing) |
| List automations | `automations.list` (each row has `sentence`, `trigger`, `last_run`, `next_run`, `arm_error`) and `automations.descriptions` |
| Fill the pickers | `automations.catalog`: trigger kinds, step kinds, every command on this device with its params, known app events, peers |
| The sentence | `automations.describe(automation)`, also for an unsaved record |
| **Next** under a schedule | `automations.preview_schedule(trigger, updated, 3)`: the engine's own `next_fire`, so the preview can't disagree with the real schedule |
| **Run up to here** | `automations.run(id, example, until, watching: true)`, then `runs.get` every 400 ms until it ends |
| **Run** in the editor | `automations.run(id, example, null, watching: true)`; `example` is null unless the trigger is a webhook or event |
| ⋯ → **Run** in the list | `automations.run(id, example, null, watching: false)` |
| Runs list, run drawer | `runs.list` / `runs.get`, with `label` (how it started) and `by_name`, `by_me`, `by_kind` (who started it) |
| Live updates | Events `automations/run` (any run change) and `automations/step_output` (a running script's last 2 KB) |
| **Full log** | `runs.log(run, step, offset, 262144)`, paged |
| Credentials, Connections | `vault.*` and `mcp.*` |

## A run, step by step

1. `start_run` loads the automation and writes `runs/<automation>/<run>.json` with every step `pending`.
2. It validates the automation again (`engine.check.validate`): the instance may have changed since the save. A problem fails the run before any step.
3. Concurrency. If another run of the same automation is active: with `skip`, the new run ends `skipped`; with `queue`, it waits, at most 10 (`MAX_QUEUED`). A queued run starts when the active one ends.
4. For each step, in order:
   - Stop if the run was canceled, or if the run timeout (`timeout_secs`, default 3600) has passed.
   - Read the step's secrets from the vault. Only here, only the names the step uses.
   - Resolve `when`. A false value skips the step (`skipped`). On a `condition` step, a false value ends the run as `ok` with the note "Stopped by condition."
   - Resolve `params` and record them, masked, as the step's `input`.
   - Dispatch with the step's timeout (capped by what's left of the run's). On failure, retry up to `retries` times, waiting 2, 4, 8, 16, 32 s.
   - Store the output, masked and cut to 64 KB (`OUTPUT_LIMIT`).
   - A failed step fails the run and skips the rest, unless `continue_on_error`. Then the rest run, and the run still ends `failed`.
5. After the run: free its slot, start the next queued run, prune old runs, and start `on_failure` if the run failed.

Commands run as the automation's `owner`, the user who last saved it. `may_run` applies the platform's own reader check with the owner's current groups, and commands that take `nn_sessionid` get a short-lived session for the owner, removed after the step.

What a template can read: `trigger.*`, `steps.<id>.ok`, `steps.<id>.ms`, `steps.<id>.error`, `steps.<id>.output.*`, `run.id`, `automation.id`, `automation.name`, and `secret:<name>`. A field that is exactly one template keeps the value's type. Text that arrives from outside (webhook data, event data, step output) and looks like a template stays text: it's never resolved again (QA S8).

**On failure.** The automation in `on_failure` starts with trigger kind `on_failure` and `trigger.data` = `{run, automation, error}`. Each hop counts in `chain`. At 3 (`MAX_CHAIN`) the next one isn't started, and the run says why. A run with `until` (**Run up to here**) or `watching` (started from the editor) never starts it.

**Alert.** A failed run fires `app NOTIFY` with kind `automations.failed` (declared in `data/automations/_ASSETS/alerts.json`, "An automation failed", on by default), title "*name* failed", the run's error, and a link to `#runs/<run>`. A run whose trigger has `watching: true` doesn't (nor one with `test: true`, from before AUT-1). On a Newbound without Alerts, nothing receives the event.

**Run.** `automations.run(id, example, until, watching)` is the one command behind every Run button. It builds the trigger of the automation's own kind with `by_button: true`, `example: true` when an example was given, and `watching: true` from the editor, and puts the example where a real trigger puts its data: `trigger.body`, `query`, `headers`, `method` for a webhook, `trigger.data` for the rest. With `until`, the run ends after that step; the rest are `skipped` with "Not run: this run stopped after step …". `by` is the caller's login id, or empty when the session can't be found (nobody is guessed). The old names stay for one version: `run_now(id, data)` starts kind `manual` with `data` as `trigger.data`; `test_run(id, sample, until)` is `run` with `watching: true`.

**How a run started, and who started it.** `runs.list` and `runs.get` add, when read: `label` (`run`, `run · example`, `run up to N` where N is the step's place, or the trigger's kind for runs nobody pressed), and `by_name` (the person's or device's name in Security; empty for a trigger word such as `schedule`, or when nobody could be told), `by_me` (it was the viewer) and `by_kind` (`person`, `peer` or empty). The record itself keeps only `by`, so a rename shows everywhere. Runs saved before AUT-1 load unchanged: `test: true` and kind `manual` read as `run`, a `test` with `until` as `run up to N`, and stored statuses such as `cancelled` stay as they were.

**Cancel.** `engine.cancel` on a queued run removes it from the queue. On a running script step it stops the script's process tree at once. Otherwise the run stops before its next step.

**Restart.** At library start (`engine.init`), runs still `running` or `queued` are marked `failed` ("Newbound stopped during this run."), leftover script process groups are stopped when they can be identified for certain (`runtime/automations/procs/`), and every enabled automation is armed again.

## Triggers

**Schedule.** One flowlang timer per automation (`automations-schedule-<id>`), calling `engine.on_timer(automation, at)`. When it fires, it starts the run and arms the next fire. A timer whose `at` no longer matches the armed time does nothing, so a save or a switch-off replaces it cleanly. `next_fire` works in the device's local time:

- `every {n, unit}` with minutes or hours (or seconds, see Settings): fixed steps from the automation's `updated` time.
- days or weeks: the local wall-clock time (`at`, or the time of the save) on every *n*th day, kept across DST changes.
- `cron`: five fields, minute by minute for up to a year; local time; both day fields restricted means either one matches. A line that matches nothing in a year is an arming error.

Only the next fire is armed, and it's always after now. A time that passes while Newbound is stopped isn't run later.

**Event.** flowlang calls an event listener with the event's data only, not its app or name. So each watched (app, event) pair gets one of 16 listener commands, `engine.event_slot_<n>`, and each slot's entry in the platform's Rust command registry is pointed at a handler that knows its pair. `rearm_events` recomputes the pairs on every save, switch and delete. A 17th pair is an arming error, kept on each automation that watches it and cleared as soon as it gets a slot. `dispatch_event` starts every enabled automation on that pair whose `match` fits: every key present, equal value, same type (an integer equals the same float).

`catalog` finds events by reading every Rust command in the store for `fire_event("app", "event", …)` with literal names, plus the events something already listens for. An event whose name is built at run time isn't found.

**Webhook.** `POST` or `PUT /automations/webhook?id=<id>` with the token in `X-Automations-Token` (or `token=` in the query). `GET` only with `allow_get`. The call starts a run and answers `202` with `{"status":"ok","run":"<id>"}`. The trigger gets `method`, `body` (JSON parsed when the content type says JSON; forms as an object; anything else as text), `query` (without `token`) and the request headers in lower case, without `cookie`, `authorization` and `x-automations-token`. Every refusal is the same `404`; a body over 1 MB is `413`. The token rules are in [security.md](security.md#webhooks).

**Manual.** `run_now(id, data)` starts a run with trigger kind `manual`, whether the automation is on or off.

## Steps

| Kind | Runs | Output |
|---|---|---|
| `command` | Any `lib.ctl.cmd` on this device (or the peer), with `params` | The command's reply. The `actions` commands answer flat, so a template reads `steps.<id>.output.<field>` |
| `script` | `scripts.run`: see [scripts.md](scripts.md) | `stdout`, `stderr`, `exit_code`, `timed_out` |
| `http` | `http.request`: see [scripts.md](scripts.md#http-steps) | `http_status`, `headers`, `body_text`, `json` |
| `mcp` | `mcp.call(server, tool, args)` | `structured`, `text`, `content` |
| `condition` | Only its `when` | `value` |

The actions:

| Command | Takes | Answers |
|---|---|---|
| `actions.zip` | `srcdir`, `destfile` (a full path that doesn't exist yet) | `ok`, `path`, `bytes`, `files`. Links are skipped |
| `actions.browse` | `path` (empty: the places) | `path`, `parent`, `folders`, `files`, `more`. At most 500 entries; hidden ones left out |
| `actions.disks` | `warn_percent` (1 to 100) | `any_over`, `none_over`, `over`, `disks` |
| `actions.check_site` | `url`, `timeout_secs` (default 10) | `up` (an answer below 400), `down`, `http_status`, `ms`, `error` |
| `actions.peer_online` | `peer` | `online`, `offline`, `name` |

Every check answers both ways because a condition only tests "true".

**MCP.** Servers are kept in `mcp/servers.json`: `stdio` (a program Newbound starts and keeps running, restarted if it dies) or `http` (streamable HTTP), with `auth` `none`, `bearer`, `header` or `oauth`. Connect waits 15 s; a call waits 60 s by default, 600 s at most. The tool list is cached for 300 s. A step saves the tool's schema fingerprint. Before each call the current schema is checked against it, and a changed tool fails the step with "*tool* on *server* changed since this automation was saved…" until the automation is saved again. OAuth: `oauth_start` returns the provider's page; the provider sends the browser back to `/automations/mcp_oauth_callback`, which accepts only a `state` this instance made, from the same browser session, within 10 minutes, once. The tokens go into the vault. Each server's log is `mcp/<id>.log`, 1 MB, rotated once.

## The page

**Frame.** The page is on Newbound's shared kit (`app.ui`, `app.tokens`, `app:header`), so the themes reach it. The header shows ⌂ Automations ▸ All · Runs · Credentials · Connections, or the open automation's name in place of the tabs, and one page action: **New automation**, **Add credential**, **Add server**, none on **Runs**, **Save** in the editor. Lists, states (loading, empty, no matches, error), toasts, the ⋯ menus, popovers (Add credential, Replace value, Regenerate token, the heads-up) and drawers (Add or Edit server, a run, Run with an example, help) are the kit's. The page checks `ui.version >= 4` and says it needs a newer Newbound on an older one. Its `index.html` keeps `"require_groups": ["admin"]`: anyone who isn't an admin goes to the sign-in page. (The kit's `"needs"` would show **No access** instead, but it runs in `app.ui`, which loads from inside this library's own control, and only admins can read that.)

**Addresses.** The page routes on the URL hash, so Back and Forward work. `#` is the list, `#new` the start screen, `#new/…` a new automation, `#edit/<id>` the editor, `#runs`, `#runs/<run>`, `#credentials` and `#connections`. The kit's forms also work: `#tab=runs`, `#q=<words>` (the page's search, filled in), `#automation=<id>`, and `#help`. Leaving an editor with unsaved changes shows a banner under the header instead, Back included.

**Keys.** Automation, run and connection rows open on Enter or Space. In a ⋯ menu, ↑ and ↓ move, and Escape or Tab closes it. Escape closes the page's own picker first, then the kit's menu, popover or drawer. `/` goes to the page's search. Ctrl+Space or ⌘+Space in a templated field opens the picker.

**Messages.** The kit's toast (`ui.toast`) only confirms something you did; the message after **Run** in the list has **View**. An error shows where it happened (DESIGN.md §X.11, §X.19, §X.21): a failed **Active** switch flips back and says why under it; a list row's **Run** or **Duplicate** says why under the automation's name; the editor's **Duplicate** or **Run** under its name row, and a failed save (also when **Run** saves first) in the problems box, which then says "…then run it again."; **Cancel run** and **Retry** under the run's head in its drawer; **Load more** under it; renaming a header or variable to a name that's there, and a chat address that isn't one, on the field; **Connect** and **Sign in** on the server's row ("Connecting…" and "Finish signing in on the page that opened…" too); and when the triggers, steps and machines to pick from didn't load, the error state above the editor and the starters, with **Try again**.

**The heads-up (AUT-1 D5).** A step is listed when it can change something or reach someone: every command, script and MCP step, and HTTP requests other than GET and HEAD. Not listed: GET and HEAD, the built-in checks (`actions.check_site`, `actions.disks`, `actions.peer_online`) and **Only if**. With nothing listed there's no heads-up. **Don't ask again** keeps, in this browser (`au.ask.<id>`), a fingerprint of each listed step (its id, kind, machine and parameters); a listed step whose fingerprint differs asks again, marked "changed".

**The example drawer.** Fields are the example's top-level values (a webhook's `body`), each keeping its type; lists and objects are edited in **JSON**. It is filled in from the last run that a real trigger of that kind started, or the last one by a button.

**Boxes and lists.** Script, JSON and text boxes insert two spaces on Tab and grow with their line count, up to 20. Name and value lists (`env`, `headers`, `query`, `form`, `match`) refuse a name that is already there.

**Remembered.** `localStorage` keeps each automation's view and its "Don't ask again". **Show details** is Newbound's (`nb-showdetails`, `app.ui`); the page's old `automations-showdetails` key is removed on load.

## Data

Everything is under `runtime/automations/` in the Newbound folder (mode 700 on Unix).

| What | Where |
|---|---|
| Automations | `automations/<id>.json`: `{id, name, description, enabled, owner, created, updated, trigger, steps, concurrency, timeout_secs, on_failure}`. A webhook trigger keeps only `token_hash` (SHA-256); the page sees `has_token` |
| Runs | `runs/<automation>/<run>.json`: `{id, automation, name, trigger, status, started, finished, by, owner, retry_of, chain, error, note, on_failure, steps[]}` |
| Script logs | `runs/<automation>/<run>/<step>.log` |
| Settings | `settings.json`: `{keep_runs}` |
| Vault | `vault.json` (ciphertexts), and `vault.key` when the key isn't in the OS keychain. Both mode 600 |
| MCP | `mcp/servers.json`, `mcp/oauth.json`, `mcp/<id>.log` |
| Scripts | `tmp/<random>/` (the script file, deleted after), `work/` (default working folder), `procs/<id>.json` (to find a script's processes after a restart) |
| Engine state | Memory only, in the platform's globals (`automations_engine`): active and queued runs, armed times, event slots. It survives a hot reload of the library, not a restart |
| Page | Browser local storage: `automations-view-<id>` (simple or full view), `au.ask.<id>` (the heads-up's "Don't ask again") |

Run `status` is one of `running`, `queued`, `ok`, `failed`, `skipped`, `cancelled`. A step's is one of `pending`, `running`, `ok`, `failed`, `skipped`. `by` is the user, `schedule`, `event`, `webhook`, or `on_failure of <id>`.

## Over the network

- A step with `peer` runs as `peer.service.exec` → the peer's `app.exec`, over the existing encrypted peer link. Before the call, this device checks that the peer is connected and has the library (`app.libs`). The command is named by its store id, read from this device's copy of the library, so both sides need the same version. The step's params, with its secrets already filled in, go to that peer only.
- The page asks a peer directly for its shells (`scripts.shells`) and for folder listings (`actions.browse`) through `/peer/remote/<peer>/`.
- HTTP steps, `check_site` and remote MCP servers reach the addresses you give them. HTTP steps always check TLS certificates.
- Webhooks come in from whatever can reach this device's HTTP port.
- Nothing else leaves the device. There is no outside service and no AI involved.

## Security

The short version; [security.md](security.md) has the full list and what was tested.

- Every command has empty readers (admins only), except `webhook` and `mcp_oauth_callback`, which are anonymous. A non-admin gets `UNAUTHORIZED` everywhere, and the page sends them to the sign-in page.
- `save` refuses a caller without a session: the saver becomes the owner, and runs use the owner's permissions.
- No command returns a secret's value. The engine reads values just before a step. Plain, base64, base64url and URL-encoded copies of each value are masked as `••••(name)` in inputs, outputs, errors, `.log` files and live output.
- A peer runs a step only if it gives this device the `admin` group.
- Script steps and local MCP servers run as the account Newbound runs as. When that account is root, `scripts.shells` says `as_root` and the script form shows a warning.

## Settings

| Setting | Where | Default | Changes |
|---|---|---|---|
| `keep_runs` | `runs.settings(keep_runs)`, stored in `settings.json` | 200 | Runs kept per automation, 1 to 10000. Pruned after every run and by `runs.prune`. No control on the page |
| `automations_allow_seconds` | `config.properties` | off | Lets a schedule repeat every *n* seconds. Meant for tests |
| `NEWBOUND_AUTOMATIONS_KEY_STORE` | Environment, read when the vault is first made | keychain if it works, else file | `file` or `keychain` |

Per automation:

| Key | Default | Range |
|---|---|---|
| `concurrency` | `skip` | `skip` or `queue` |
| `timeout_secs` (the run) | 3600 | 1 to 86400 |
| `on_failure` | none | another automation's id, not its own |

Per step:

| Key | Default | Range |
|---|---|---|
| `timeout_secs` | 300 (the page uses 600 for scripts, 30 for HTTP) | 1 to 86400 (the page allows up to 3600 for commands and MCP, 600 for HTTP) |
| `retries` | 0 | 0 to 5 |
| `continue_on_error` | false | |
| `when` | none | a template or text; false is `false`, `0`, `null`, empty or `"false"` |
| `peer` | none (this device) | a peer id. Not on a condition step |

## Limits and edge cases

- A name is at most 200 characters, a description 4000, an automation 100 steps. A step id is 1 to 64 letters, digits, `_` or `-`.
- Schedules use local time only; a `tz` other than `local` is refused. Missed times aren't run after a restart.
- At most 16 different (app, event) pairs are watched at once. The 17th says so in its row, and no other row does. When one of the 16 is turned off or deleted, the 17th gets its slot, and its row stops saying it isn't watched.
- `duplicate` copies the automation turned off and without a webhook token. Saving the copy makes its token.
- `run` (and the old `run_now`) and **Run** ignore the on/off switch.
- `retry` copies the old run's trigger as it was, including `until` and `watching`, so retrying a **Run up to here** is another one. A trigger from before AUT-1 with `test: true` is retried with `by_button` and `watching` instead.
- The Runs tab says "The newest 200 of each automation are kept." as fixed text. With another `keep_runs` it's wrong.
- `description` is saved and returned, but the editor has no field for it, and list rows show the sentence instead.
- The webhook note about who can reach this device reads the page's own address, not `http_address`. A page opened as `localhost` says only this computer can call the URL, even when Newbound listens on every address.
- The goal **Use a connected app** says "An app you added on the Connections tab", but it also counts installed `conn_*` command libraries, which aren't added there.
- `automations.automations` still has three starters (`#new/nightly`, `#new/webhook`, `#new/disks`) that no button opens, and an unused `renderEmptyOld`.
- `runs.delete` exists, but the page has no button for it.
- Escape doesn't close the moments or goals list on **What should happen?**. The lists open inside the card, not as popovers.
- Tab never leaves one of the code boxes forwards. Shift+Tab leaves it backwards.

## Feature checks

Setup for every check unless it says otherwise: a test instance with Automations, signed in as admin. Checks that need another machine use two instances linked as peers in an isolated network (the peer tests refuse to run outside one).

Automated tests are in `automations/tests/`; each test name starts with its code: `records.rs` (r), `triggers.rs` (t), `engine.rs` (e), `scripts.rs` (x), `http.rs` (h), `mcp.rs` (m), `integration.rs` (i), `vault.rs` (v), `actions.rs` (a), `beginner.rs` (b), `aut1.rs` (u: the Run button, AUT-1), `qa_scenarios.rs` (q), `qa_security.rs` (s), `peers.rs` (p) and `qa_peers.rs` (q2). The N cases are headless-browser checks in `qa/7-beginner/qa7.py`, run by hand against a test instance, not by `cargo test`. K names a browser task in `kitmove/automations.mjs`, which Newbound's kit-move suite runs as `kitmove/README.md` describes. The full map, with the code behind each feature, is `kitmove/ledgers/automations.md`.

| ID | Steps | Expected | Test |
|---|---|---|---|
| `AUTO-01` | Save two automations; open Automations | One row each, sorted by name, with sentence, trigger, last and next run, switch | r01, b04; K `list` |
| `AUTO-02` | Turn off a schedule, an event and a webhook automation; fire each | No new runs; the webhook answers 404 | r04, t11; K `list` |
| `AUTO-03` | ⋯ → **Run** on an automation that is off | A run starts, labeled `run`; **View** shows it | t01, b01; K `list`, `example-drawer` |
| `AUTO-04` | ⋯ → **Duplicate** | "*name* (copy)", turned off | r05; K `list` |
| `AUTO-05` | ⋯ → **Delete automation…**; Escape; again, type the name, Enter; delete one whose run is going | Escape puts the box away and deletes nothing; the name deletes the automation and its runs; a run still going is cancelled and no runs folder comes back | r06, t07_delete_cancels_a_run_in_progress_and_no_runs_folder_comes_back, t07_delete_keeping_history_cancels_the_run_and_keeps_its_record; K `list`, `delete-inline` |
| `AUTO-06` | Save 17 event automations on different events; save one of the 16 again; turn one off; delete one | The 17th row shows the slot error in red, and only that row; once a slot is free, the 17th runs and its error goes | t12, t13, t14, t15; K `trigger-problem` |
| `AUTO-07` | **New automation**; click each moment, then **Post to a chat** | A simple-view draft with the right sentence | N01, N02; K `start`, `sentence` |
| `AUTO-08` | Open each recipe; fill the blanks; save; **Run** | **Save** is off until "Ready to save"; each saves and its run is OK | N03; K `start`, `recipe`, `backup-recipe` (only the backup recipe is filled in and saved; its run is b05) |
| `AUTO-09` | Backup recipe with "post to a chat if it fails" | Two automations saved; the first has the second as `on_failure` | b05, N03; K `backup-recipe` |
| `AUTO-10` | Folder blank: open `/tmp`, press **Up**; open a folder the account can't read | Listing and **Up** work; the refused folder says so | a01, N04 |
| `AUTO-11` | With no peers, open **Tell me when a machine goes offline** | "No other machines yet. Connect one in the Peers app first."; can't save | N03; K `machine-offline` |
| `AUTO-12` | **Open the full editor**; reload; **Simple view** | The view is kept per automation after reload | N01; K `views` |
| `AUTO-13` | Edit a step | The editor's sentence changes and equals the list row after save | b04, N08; K `editor` (the sentence is not compared) |
| `AUTO-14` | **Add step** with no MCP servers | Each goal adds its step; **MCP tool** and **Use a connected app** are gray with a reason | N09; K `add-step` |
| `AUTO-15` | A failing step with **Retries** 2; one with a short timeout; one with **May fail without stopping the run** | 3 attempts with backoff; the timeout fails that step only; the run continues and ends `failed` | e07, e06, e03 |
| `AUTO-16` | **Run up to here** on step 1; open **{ }** in step 2; click a field | The last value shows; the field becomes a chip; ✕ clears it | N06; K `picker` (✕ is not checked) |
| `AUTO-17` | Save with a template that points at a later step and an unknown command | Problems listed at the top and on each step | `bad_templates_and_missing_commands_are_refused_at_save`, r03 |
| `AUTO-18` | Change the name; click **Automations** in the header | A banner, "*name* has unsaved changes.", with **Keep editing** and **Discard changes** | K `editor` |
| `AUTO-19` | Turn on **Show details** on a step that used a credential | **Why**, **Last run**, **Saved as** in that order; the credential shows as `••••(name)` | N07; K `editor` (only that the switch stays on) |
| `AUTO-20` | Schedule every 2 hours; then a cron line | **Next** shows 3 times; the list's next run equals the first; it fires and arms again | t02, `engine.test_schedule` |
| `AUTO-21` | Event trigger with a two-key **Only when**; fire matching and non-matching events | Only the matching event starts a run | t04, q3 |
| `AUTO-22` | Save a webhook automation; reload; **Regenerate token** | Token shown once, gone after reload; a new token replaces it | r08 |
| `AUTO-23` | Call the webhook with a wrong token, an unknown id, GET, and while off; then a 2 MB body | The same 404 each time; 413 for the body | t05, t06, s5 |
| `AUTO-24` | A command step the owner's groups can't run | The step fails; the owner's permissions apply | e01, e05 |
| `AUTO-25` | Script step with env and a secret; one that runs past its timeout | Output and exit code recorded; the whole process tree stops on timeout | x01, x04, x08 |
| `AUTO-26` | HTTP step with JSON body and `expect` [404] against a server answering 404 | Step OK; without `expect` it fails | h01, h02, h06 |
| `AUTO-27` | MCP step; change the tool's schema on the server; run | The step fails with "changed since this automation was saved…"; saving again fixes it | i03, q4 |
| `AUTO-28` | Condition step on `{{steps.s1.output.down}}` with the site up | The run ends `ok` with "Stopped by condition."; later steps skipped | e04, a06 |
| `AUTO-29` | Run each action | Each answers both ways (`up`/`down`, …) | a01–a05, `actions.test_actions` |
| `AUTO-30` | Script step on peer B; then stop B and run again | Runs in B's folder; then fails in under 10 s with "… is offline", later step skipped | p01–p03, q2 |
| `AUTO-31` | **Run up to here** on step 2 of 3 | Steps 1 and 2 run, step 3 skipped; the run is labeled `run up to 2`; result shown in the step | b01, u02, N05 |
| `AUTO-32` | **Run…** on a webhook automation with an example body | The run uses the example as `trigger.body`, is labeled `run · example`, and its record says `example`, not `test` | u01, u06 |
| `AUTO-33` | Start a long run twice with `skip`; then with `queue` | Second is `skipped`; with `queue` it waits and then runs | t08 |
| `AUTO-34` | A failing automation whose on-failure automation also fails, in a loop | Each starts the next; the chain stops at 3 with a note | t10 |
| `AUTO-35` | A run from the list fails; a run from the editor fails | One `automations.failed` alert, for the list run only; only the list run starts on failure | e11, u03 |
| `AUTO-36` | Kill Newbound during a long script; start it again | Run `failed` "Newbound stopped during this run."; the script's processes are gone; the schedule fires again | t07, q6 |
| `AUTO-37` | 60 runs; open Runs; filter by status; **Load more** | 50 rows, then the rest; filter shows only that status | e09; K `tabs`, `list`, `run-detail` |
| `AUTO-38` | Open a running script step's run | **Live output** updates; **Full log** pages through the whole log | x05; K `run-detail` |
| `AUTO-39` | **Cancel** during a script step | The script's process group is gone; run `cancelled` | t09, i02 |
| `AUTO-40` | **Retry** a failed run | A new run with the same trigger and **Retry of** | e10 |
| `AUTO-41` | Set `keep_runs` to 3; run 5 times | 3 runs kept | e09 |
| `AUTO-42` | Add a credential; read `vault.list`, `vault.json` and every answer | The value appears nowhere; **Replace value** changes it | v01, v02, v05; K `tabs`, `credential` |
| `AUTO-43` | Use a credential in every kind of step; search all files and answers; delete it while in use | No form of the value anywhere; delete names what uses it and is refused without `force` | i01, s3, v06 |
| `AUTO-44` | Add a local and a remote server; sign in to an OAuth server | Both connect and list tools; tokens land in the vault | m01, m02, m12; K `tabs` (the empty tab only) |
| `AUTO-45` | Call every command as anonymous and as a non-admin | All `UNAUTHORIZED` but `webhook` and `mcp_oauth_callback` | s1, r07; K `signed-out`, `non-admin` (the non-admin task only records where it lands) |
| `AUTO-46` | Open each tab; press **Back**; open `#connections` and `#edit/<id>` directly | The address follows the tab; each address opens its page | K `tabs`, `sentence`, `editor` (**Forward** is not checked) |
| `AUTO-47` | Tab to a row and press Enter; open ⋯, press ↓, then Escape; open the **{ }** picker with Ctrl+Space | The editor opens; the highlight moves; the menu closes; the picker opens | K `keyboard` (Space, the picker and the run drawer are not checked) |
| `AUTO-48` | **Save**, then ⋯ → **Duplicate** | "*name* saved.", then "Duplicated as …" | K `list` (the messages are not read) |
| `AUTO-49` | Use a credential in a step; on **Credentials**, hold the mouse over its **Used by** value, then Tab to it and press Escape | A list with the automation and step; Escape closes it | K `used-by` |
| `AUTO-50` | In the **Script** box, type 6 lines and press Tab | Two spaces at the cursor; the box grows | K `code-box` |
| `AUTO-51` | Add two variables; rename the second to the first's name | "There is already a …"; the old name stays | K `rename-key` (headers only) |
| `AUTO-52` | Turn on **Show details**; reload | It's still on | K `editor` |
| `AUTO-53` | **Run** on an automation with a GET and a script step: Cancel, Escape, then **Don't ask again** and **Run**; **Run** again; change the script; **Run** | Only the script is listed; Cancel and Escape start nothing; the second **Run** doesn't ask; after the change it asks, "Step 2 changed…" | K `heads-up` |
| `AUTO-54` | ⋯ → **Run…** on a webhook automation; switch to JSON, change the body, back to Fields; **Run** | **Then, for real** lists the POST; the field shows the JSON's value; the run is labeled `run · example` | K `example-drawer` |
| `AUTO-55` | Two automations; press `/` and type part of one name; then a word nothing has; open `#q=hello` | Only the match stays; "No automations match …" with **Clear search**; the address fills in the search | K `page-search` |
| `AUTO-56` | Runs by you, by a schedule and by another person | **By** shows only with the other person's run: their name, or "you"; a schedule's run names nobody | u04, u05 (the column itself is not checked) |

Most backend checks are covered by `cargo test`. The page's flows are covered by the kit-move tasks and `qa7.py`, and neither is part of this repo's CI. Every check has an automated test now.
