# 7-BEGINNER report: the beginner flow

**TL;DR.** All 7 screens of the approved mockup are built. New automations start from a sentence
("When ___, then ___") or one of six recipes with blanks. Steps can be tried one at a time, the
value picker shows real values, Add step is grouped by goal, Show details explains each field
(Why / Last run / Saved as), and the list reads as sentences. Today's editor is one click away.
Nothing needs the Agent app or a model. Tests: the suite (see below), QA cases 18/18, the polish
audit clean at 375 / 768 / 1440 and zoom 2.

Spec: `~/Desktop/newbound-work/specs/automations/7-BEGINNER.md`. Mockup: `qa/7-beginner/mockup.html`.

## What changed

| Phase | Commit | What |
|---|---|---|
| B0 | `cd306e0` | The approved mockup, copied in. New test host `nb-auto-host-0352` (newbound 149d0329, flowlang 0.3.52), instance `nb-auto-8` (:34208). Baseline 152 / 0 / 3. |
| B1 | `9f9a629` | `automations.describe {automation}`: one plain sentence (and its parts) for a saved or unsaved record. List rows carry the same `sentence`. |
| B1 | `5ab5ac8` | `test_run` takes `until` (a step id): the run stops after that step, the rest are recorded as not run, and a try never starts `on_failure`. Run summaries carry `test`. |
| B2 | `cde97b8` | New control `automations.actions`: `browse`, `disks`, `check_site`, `peer_online`, `zip`. FLAT replies with fields at the top (`steps.<id>.output.<field>`). Every check answers both ways (`up`/`down`, `online`/`offline`, `any_over`/`none_over`), because a condition can only test "true". New crates: `sysinfo =0.40.5` (disk only), `zip =9.9.0` (pure-Rust deflate): nothing shells out to `df` or `zip`. |
| B5 | `e597457` | The sentence reads generic step names ("Check a website", "Only continue if…") as what the step does: "open example.com, then stop unless Check a website › Is down". |
| B3–B7 | `7d8d5ab` | The page: start screen, goal menu, recipes with blank pickers (interval, time, folder browser, machines, chat address or credential, text, script, choice), simple view with Try this step and plain forms for the built-in actions, the value picker with names and last values, value chips, the three-row Show details, sentence list rows. |
| B8 | `839ac5c` | QA fixes: arrow keys in every option list; details for the HTTP form's compound "Request" row. `qa/7-beginner/qa7.py`. |
| B9 | `f205abf` | Audit fixes: ellipsis on long paths in a try result's details; mono values 1px low to share their labels' baseline. `qa/7-beginner/audit7.py`. |

## Tests

| What | Result |
|---|---|
| Crate suite against `nb-auto-host-0352` (`cargo test --release --features=serde_support`) | **174 passed, 0 failed, 3 ignored** (152 at baseline; rustc 1.97 here, CI runs stable) |
| New tests | `tests/beginner.rs` (b01–b04: try until, refused unknown step, a try never starts on_failure, describe = list), `tests/actions.rs` (a01–a06, incl. a condition reading `down`), in-store `actions.test_actions` (9 checks), unit tests for the sentence, disks, sites, browse and zip |
| Store check (`dev.dev.rebuild_lib`, then `git diff`) | no diff |
| QA cases N01–N12 (`qa7.py`, headless Chrome) | 18 / 18, no console errors |
| Polish audit (`audit7.py`): 16 states × 1440 / 768 / 375 / zoom 2 | no sideways scroll, no overlaps, all controls 34px, no clipped text |
| Screenshots | `qa/7-beginner/shots/` (22, Checkpoint B) |

QA cases in detail:
- N01 New automation → start screen; Open the full editor → empty full editor. **pass**
- N02 each of the 4 moments + Post to a chat → a simple-view draft with the right sentence. **pass**
- N03 recipes: backup (zip written, failure companion saved and set as on_failure), disks, website (chat got the message), form (webhook test with a sample, chat got it), all machines: filled, saved, test run ok. **pass**. "Tell me when a machine goes offline" needs another machine: with none, it says "No other machines yet. Connect one in the Peers app first." and can't be saved. **pass (as designed)**; a real run needs a peer (see below).
- N04 folder picker: into /tmp and back up; /root says "this machine doesn't allow it". **pass**
- N05 Try this step on step 2: steps 1–2 ran, step 3 not run, the run is marked test. **pass**
- N06 picker shows the last values; a pick makes a chip ("Open … › Is down"); ✕ clears it; mixed text stays text. **pass**
- N07 Show details: Why / Last run / Saved as in that order; a credential shows as `••••(name)`. **pass**
- N08 the list row and the editor say the same sentence. **pass**
- N09 every goal adds its step; "Use a connected app" is disabled with a reason when there are none. **pass**
- N10 with the Agent app absent, nothing mentions AI, an agent or a model. **pass**
- N11 a name like `<img src=x onerror=alert(1)>` shows as text in the list, editor and sentence. **pass**
- N12 keyboard: option lists move with the arrow keys; no visible control is out of the Tab order. **pass** (scripted; a by-hand keyboard pass is still worth doing)

## Platforms

| | Result |
|---|---|
| Linux (this machine) | real: suite, QA cases, audit |
| macOS, Windows | CI runs the suite on both (`.github/workflows/test.yml`); the new actions use crates that support both (sysinfo, zip). The page is the same on every OS. |
| NixOS | not tested; no fixed paths are used |
| Raspberry Pi | not tested (the 32-bit flowlang build is the known blocker) |

## Differences from the mockup (decided in the spec, 2026-12-15)

- **No "Show me a notice"**: Newbound has no notification command. "Tell someone" is Post to a chat; a recipe's "if it fails" offers "post to a chat" or "just mark it failed".
- **No "Page title"**: the website check returns Answer, Answer time, Is up, Is down and Problem.
- **Six recipes**, not "14".
- **Chips only for single values**: mixed text such as `Backup of {{run.id}}` stays text.
- The goal menu's "Is a machine online?" and the "offline" recipe need another machine connected through the Peers app.

## Not done here

- **Publish v3** for other devices: publish from the live machine after merging, as #3 did for v2 (it signs the package with that machine).
- A real run of the "offline" recipe and of steps on a peer (the test instance has no peers by design).
- A by-hand keyboard and screen-reader pass.

## Process issues

- `dev.code.upsert_command`'s compile sometimes built an old copy of another command in the same control (a stale `disks.rs` after it had been fixed). `dev.dev.rebuild_lib` always built the right one; it's what the store check uses anyway.
- `reply_obj` nests a command's answer under `data`; step commands must answer FLAT at the top level or templates read `output.data.…`. The actions use `flat_ok`.
- The page facets are big (the js is ~175 KB): `tools/nb.py call` can't pass them on the command line; they went up with a small HTTP script.
