# Automations

An app for [Newbound](https://github.com/mraiser/newbound): a trigger (a
schedule, an app event, a webhook or a click) starts a short list of steps
(commands, local scripts, HTTP requests, MCP tools, conditions), and every
run is recorded step by step. A step can run on this machine or on another
of your machines (a peer). Library id `automations`, page `/automations/`.
Admins only.

Docs: [user guide](docs/guide.md) · [how it works](docs/how-it-works.md).

On a Newbound with **Alerts** (mraiser/newbound#76), a failed run pops up
"<name> failed" on any open Newbound page (or as a system notification), with
the error and a link to the run. Test runs don't alert. Settings → Alerts →
**An automation failed** turns it off. The kind is declared in
`data/automations/_ASSETS/alerts.json`.

## Not for release yet

Automations runs programs and holds credentials. Until the Newbound core
security changes it depends on are released, install it **only on
disposable test instances**: not on an instance other people can reach, not
on your everyday instance, and not on a real peer. `docs/security.md` says
what it can do and what was tested.

## Layout

- `data/automations/` - the library's store: the source of truth. Change it
  only through the `dev.code` commands, never by hand.
- `automations/` - the Rust crate (an FFI dylib), generated from the store
  by `newbound rebuild` / `dev.dev.rebuild_lib`. Commit the store and the
  generated source together.
- `automations/tests/` - integration tests (below).
- `tools/nb.py` - makes, signs in to and drives a disposable instance.
- `docs/` - `scripts.md` (script and HTTP steps, privileged commands),
  `security.md` (who can do what, secrets, webhooks, what wasn't tested).
- `qa/` - the build sessions' reports and screenshots.

## Try it on a test instance

You need a Newbound checkout with a release build (the "host"; `cargo
build --release --features=serde_support`) whose flowlang version matches
this crate's. Then, from this repo:

```bash
(cd automations && cargo build --release --features=serde_support)
python3 tools/nb.py /path/to/test-instance make-instance . 34299 /path/to/newbound
python3 tools/nb.py /path/to/test-instance new-admin
cd /path/to/test-instance && /path/to/newbound/target/release/newbound
```

`make-instance` copies the host's core store and runtime files (never its
identity keys) into a new folder, links `data/automations` and
`automations` to this repo, sets up the app and writes a `config.properties`
with `headless=true`, `127.0.0.1`, the HTTP port you give, and the apps
`app,dev,security,automations` (no Peers app, so it doesn't announce
itself). `new-admin` makes an admin account; its password is only in the
instance's `runtime/qa/accounts.properties`. Open
`http://127.0.0.1:34299/automations/` and sign in as `admin`.

To keep the vault key in a file instead of the OS keychain, start the
instance with `NEWBOUND_AUTOMATIONS_KEY_STORE=file` before the first secret.

## Tests

Unit tests live in the command sources; integration tests boot a
disposable instance per test from the host:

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
running instance. Set `NEWBOUND_TEST_KEEP=1` to keep the folders. Secrets in
tests are random throwaway values; the vault key goes to a file, never the
OS keychain.

The peer tests (`tests/peers.rs`, `tests/qa_peers.rs`) start instances with
the Peers app, whose LAN discovery broadcasts on UDP port 5770, so they are
skipped unless asked for, and then refuse to run outside an isolated
network. On Linux, build first, then run them in a fresh user + network
namespace:

```bash
cargo test --release --features=serde_support --no-run
unshare -rn sh -c 'ip link set lo up && AUTOMATIONS_TEST_HOST=/path/to/newbound \
  cargo test --offline --release --features=serde_support --test peers --test qa_peers -- --ignored'
```

Each control with logic also has in-store `test_*` commands
(`engine.test_templates`, `engine.test_schedule`, `engine.test_run`,
`automations.test_records`, `scripts.test_scripts`, `http.test_http`,
`vault.test_vault`, `mcp.test_mcp`), runnable from the IDE;
`tests/instore.rs` and `tests/qa_scenarios.rs` (Q0) run them all.

The QA tests (`qa_scenarios.rs`, `qa_security.rs`, `qa_peers.rs`) are the
end-to-end scenarios and the security sweep of `qa/6-qa/REPORT.md`.
`qa/6-qa/s3_live_sweep.py <instance> <repo>...` repeats the secret sweep
on a long-lived test instance and the repos' history.
