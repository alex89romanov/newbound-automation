# Automations in the kit-move suite

Automations moves onto Newbound's shared UI kit in wave 1. Newbound's kit-move
suite (`tools/kitmove/` in mraiser/newbound) proves that the move loses
nothing. Newbound's repo never names this library, so the app's part of the
suite lives here:

- `kitmove.json`: the app's config. It names the root control, the docs, the
  library and its Rust crate, the test-only vault key store and the commands
  the contract step may call.
- `automations.mjs`: the browser tasks. They click through the real page in
  headless Chrome, on disposable sandboxes.
- `ledgers/`: what the page does today, taken from `origin/main` cfbe169
  (AUT-1 R1–R2 merged: the page says Run and calls `automations.run`) before
  any work on the move. The first baseline, on ec793bd, is in git history.
  - `automations.json`: features, code review, contracts.
  - `automations.scan.json`: the code scan.
  - `automations.md`: the readable view.
  - `automations.baseline.json`: calls and screens.

## Run it

From a Newbound checkout with a release build:

1. Build this crate with the same flowlang as the host (`automations/`
   pins 0.3.55, the same as core since 13dab42e):

   ```bash
   cargo build --release --features=serde_support
   ```

2. Run the suite:

   ```bash
   KITMOVE_APP_DIRS=<this folder> python3 tools/kitmove/kitmove.py run automations
   KITMOVE_APP_DIRS=<this folder> python3 tools/kitmove/kitmove.py check automations --before origin/master
   ```

`check` compares the app's `origin/main` (before) with this checkout (after).
Use `--app-before` and `--app-after` to pick other refs or folders.

## The move

The AUT-1 R3–R4 pieces ride with the move. Each one is listed in the ledger
as an expected change:

- the Run with an example drawer;
- the heads-up popover;
- the run labels;
- the By column.

Every feature has a test, browser or Rust. The last nine (AUTO-06, 09, 11,
12, 14, 16 and AUTO-L04 to L06) got theirs in one PR: a browser task each,
plus Rust tests for the server side of AUTO-06 (triggers.rs t12) and AUTO-09
(beginner.rs b05). AUTO-06 is marked "partly": its main case works, and
triggers.rs t13 to t15 record three problems around it (ignored until
fixed; see `docs/how-it-works.md`, Limits and edge cases). The qa7.py N cases
still cover some of the same ground by hand.
