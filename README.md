# Automations

An app for [Newbound](https://github.com/mraiser/newbound): a trigger (a
schedule, an app event, a webhook or a click) starts a short list of steps
(commands, local scripts, HTTP requests, MCP tools, conditions), and every
run is recorded step by step. Library id `automations`, page
`/automations/`. Admins only. Still being built; not ready for use.

## Layout

- `data/automations/` - the library's store: the source of truth. Change it
  only through the `dev.code` commands, never by hand.
- `automations/` - the Rust crate (an FFI dylib), generated from the store
  by `newbound rebuild` / `dev.dev.rebuild_lib`. Commit the store and the
  generated source together.
- `automations/tests/` - integration tests (below).
- `tools/nb.py` - makes, signs in to and drives a disposable instance.

## Tests

Unit tests live in the command sources; integration tests boot a
disposable instance per test from a Newbound checkout that has a release
build (the "test host"):

```bash
export AUTOMATIONS_TEST_HOST=/path/to/newbound   # built with: cargo build --release --features=serde_support
cd automations
cargo test --release --features=serde_support
```

On Windows set the variable with `$env:AUTOMATIONS_TEST_HOST = "C:\path\to\newbound"`
(PowerShell). Build with `--features=serde_support` like the host; the
test run leaves the dylib in `target/release/`, and each instance loads a
copy of it. The host and this crate must use the same flowlang version, or
the instance refuses the library (its log says "ABI contract mismatch").

Each test copies what it needs into a fresh folder under the system temp
dir, starts the host's `newbound` binary there on a free localhost port
(without the Peers app, so it never announces itself), and deletes the
folder afterwards. Nothing is written to the host checkout, this repo or a
running instance. Set `NEWBOUND_TEST_KEEP=1` to keep the folders.

The peer tests (`tests/peers.rs`) start instances with the Peers app,
whose LAN discovery broadcasts on UDP port 5770, so they are skipped
unless asked for, and then refuse to run outside an isolated network.
On Linux, run them in a fresh user + network namespace:

```bash
unshare -rn sh -c 'ip link set lo up && AUTOMATIONS_TEST_HOST=/path/to/newbound \
  cargo test --offline --release --features=serde_support --test peers -- --ignored'
```

Each control with logic also has in-store `test_*` commands
(`engine.test_templates`, `engine.test_schedule`, `engine.test_run`,
`automations.test_records`), runnable from the IDE; `tests/instore.rs`
runs them all.

