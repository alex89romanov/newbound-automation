# Session 3 (VAULT+MCP): report

Branch `vault-mcp`, from `foundation` `d9f38ca`. Nothing pushed. Spec: `3-VAULT-MCP.md`; contracts:
`00-COMMON.md` §4.5 and §9.9.

## Tickets

| Commit | Ticket | What |
|---|---|---|
| `962e380` | V1, V2 | `automations.vault`: `core` (encryption, key store, the engine hook), `list`, `set`, `delete`, `used_by`, `test_vault`. `tests/vault.rs`. |
| `a7df7ea` | M1–M5 | `automations.mcp`: `client` (shared code), `servers`, `add_server`, `remove_server`, `connect`, `tools`, `call`, `test_mcp`. Fake MCP server `tests/support/fake_mcp.rs`, `tests/mcp.rs`. |
| `ef1ebdc` | M4 | A call with a fingerprint checks it against a freshly listed definition. |
| `28d0eff` | M6 | OAuth 2.1 sign-in: `mcp.oauth_start`, `automations.mcp_oauth_callback` (anonymous, main control), tokens in the vault, refresh, "Sign in again". |
| this commit | QA | This report. |

All commands are FLAT and admin-only, except `automations.mcp_oauth_callback` (groups
`anonymous`; it does nothing without a valid state from the same browser session).

### For the engine (also in 00-COMMON §9.9)

- `crate::automations::vault::core::resolve(names: &[String]) -> Result<HashMap<String, String>, String>`:
  the body of `engine::files::resolve_secrets` at merge.
- `crate::automations::vault::core::store(name, kind, value, note, by)`, `forget(name)`,
  `exists(name)`.
- `automations.mcp.call {server, tool, args, fingerprint, timeout_secs}` → `{status: "ok", ok,
  structured, text, content, ms, server, tool[, error]}`; refusals are `{status: "err", msg}`.
- Fingerprint: SHA-256 hex of the canonical JSON (sorted keys, no whitespace) of `{name,
  input_schema, output_schema}`, `output_schema` null when absent.

## Crates

Exact versions, added with `dev.libsettings` (the existing `getrandom` and `sha2` lines kept):

| Crate | Version / features | Why |
|---|---|---|
| chacha20poly1305 | =0.11.0, `alloc` only | XChaCha20-Poly1305 (RustCrypto, pure Rust) |
| keyring | =4.2.0, default off, `v1` | macOS Keychain, Windows Credential Manager, Linux/BSD/Pi Secret Service over zbus (pure Rust: no libdbus, no OpenSSL) |
| zeroize | =1.9.2 | wipe keys and plaintext buffers |
| base64 | =0.22.1 | nonce and ciphertext in vault.json |
| rmcp | =3.10.0, default off: `client`, `transport-child-process`, `transport-streamable-http-client-reqwest`, `reqwest-tls-no-provider`, `auth` | the official Rust MCP SDK (3.11.0 was a day old) |
| rustls | =0.23.46, default off: `ring`, `std`, `tls12`, `logging` | TLS with ring instead of aws-lc: no cmake/NASM on Windows or the Pi |
| tokio | =1.54.1: `rt-multi-thread`, `time`, `sync`, `process`, `io-util` | rmcp's runtime |
| process-wrap | =10.0.1, `tokio1` | process group (Unix) / Job Object (Windows) for stdio servers |
| http | =1.5.0 | header names for `auth.kind: header` |
| reqwest | =0.13.5, default off | the HTTP client for OAuth connections (same build rmcp uses) |
| async-trait | =0.1.92 | the vault-backed OAuth credential store |

## Tests

`AUTOMATIONS_TEST_HOST=/home/gm/Desktop/nb-auto-host cargo test --release --features=serde_support`
in `automations/`: **43 passed, 0 failed, 1 ignored** (Linux).

| Suite | Count | Covers |
|---|---|---|
| unit (`--lib`) | 4 here (+ 9 of session 1) | vault self-checks, AEAD name binding, names; MCP client self-checks |
| `tests/vault.rs` | 7 | V01–V07 |
| `tests/mcp.rs` | 10 | M01, M02, M03+M04+M05+M08, M06+M07 (+ fresh list for a fingerprint), M09 (Unix), M10, M11, M12 ×2, admin only |
| in-store | `vault.test_vault` 19/19, `mcp.test_mcp` 38/38 | pure functions, temp folders, a fake keychain |
| ignored | 1 | `os_keychain_roundtrip`: the real OS keychain with a throwaway entry (service `newbound-automations-test`, random account, deleted at the end). Run by hand on this machine (unlocked gnome-keyring): passed, entry gone afterwards. |

What the MCP tests do: a hand-written fake MCP server (stdio and streamable HTTP; tools `echo`,
`fail`, `slow`, `image`), and with `--oauth` also a fake OAuth authorization server (metadata,
dynamic registration, authorize with a PKCE S256 check, token, refresh, revoke). No test talks to
a real service. Every test instance runs with `NEWBOUND_AUTOMATIONS_KEY_STORE=file`.

Not tested: macOS, Windows, NixOS, the Pi (see Platforms); an `mcp` step on another peer (that's
the engine's `peer.remote` path); the OAuth flow against a real provider; client ID metadata
documents (rmcp supports them; this app doesn't host one).

## Platforms

| | Vault | MCP client |
|---|---|---|
| Linux (this machine, x86_64) | real: file store in every test; keychain real through the throwaway test (gnome-keyring) | real: stdio + streamable HTTP + OAuth |
| NixOS | not tested. No fixed paths: stdio programs are found on `PATH`; D-Bus and TLS are pure Rust | not tested |
| macOS (Apple Silicon) | not tested, not compiled here. Keychain through keyring's apple-native store | not tested. Process group as on Linux |
| Windows | not tested, not compiled here. Credential Manager; `vault.json`/`vault.key` rely on the user profile's ACL (no chmod on Windows) | not tested. Job Object for the server's process tree; `PATHEXT` lookup |
| Raspberry Pi (aarch64 Linux) | not tested. Headless: no Secret Service, so the file store is expected | not tested. ring builds on aarch64 |

## How it works (short)

- **Vault.** `runtime/automations/vault.json` (0600 from creation): `{version: 1, key_store,
  entries: {name: {kind, note, created, updated, by, nonce, ciphertext}}}`. XChaCha20-Poly1305
  with the name as associated data. The key is 32 random bytes in the OS keychain (service
  `newbound-automations`, account = a hash of the instance's `runtime/` path) when it works, else
  `vault.key` (0600 from creation). `vault.json` records which; a key that can't be read fails
  every call with a sentence and no new key is made while secrets exist. Values are decrypted
  only in `resolve` and never cached; keys and plaintext buffers are zeroized where they are ours
  (copies the platform makes of a `set` parameter can't be).
- **MCP.** One tokio runtime (2 workers) for the library; commands wait on it from their own
  thread. One connection per server. stdio: one child per server in its own process group
  (Unix) or Job Object (Windows), stderr to `mcp/<id>.log` (1 MB, rotated once, secrets
  redacted), restarted on next use after it dies with backoff 1, 2, 4 … 60 s. Connect timeout
  15 s, call timeout 1–600 s (default 60). Protocol: `initialize` with 2025-11-25; answers from
  2024-11-05 to 2025-11-25 are accepted. Tool lists are cached 5 minutes or until
  `tools/list_changed`; a call with a fingerprint lists fresh. Argument check: type (incl. lists
  of types, integer), enum, const, required, nested properties, `additionalProperties: false`,
  array items. Not checked: `$ref`, `oneOf/anyOf/allOf`, formats, patterns, ranges, lengths.
- **OAuth.** rmcp's auth module (discovery from the 401 challenge, dynamic registration or a
  configured client id, PKCE S256, refresh 30 s before expiry on every request) with a credential
  store that keeps the tokens in the vault (`mcp_<server>_access`, `mcp_<server>_refresh`, kind
  `oauth`) and the rest in `mcp/oauth.json`. `state` is in memory, tied to the admin's browser
  session (the session cookie has no SameSite, so it comes back on the provider's redirect), valid
  10 minutes, once. The redirect address is `<origin>/automations/mcp_oauth_callback`, `origin`
  being what the UI sends (`window.location.origin`); it must be reachable from that browser.

## Deviations

- Two shared-code commands, `vault.core` and `mcp.client` (like `engine.files`), not in §4.1.
- One commit per pair of tickets (V1+V2, M1–M5): the shared module and the control record hold
  both.
- `add_server(server, nn_sessionid)` takes one JSON object; `server.id` of an existing server
  edits it.
- `remove_server` doesn't refuse when steps use the server; it lists them in `used_by`.
- A dead stdio server is restarted on its next use, not at once; if the backoff wait would be
  over 5 s the call is refused with a sentence.
- `env` values must be vault names (no plain environment variables).
- Replies say `process_id`, never `pid` (the platform's envelope has its own `pid`).
- No legacy SSE transport and no 2026-07-28 `server/discover` lifecycle.
- `mcp.oauth_start` takes `origin` (the browser's address) instead of reading the request's Host
  header, which `app.exec` doesn't pass to commands. Without it, `http://127.0.0.1:<http_port>`.
- The OAuth sign-in page uses fixed colours close to the graphite theme: it is served on its own,
  without the app kit.
- `used_by` items for servers are `{server, name, field}` (`auth.secret`, `auth.refresh_secret`,
  `env.<VAR>`).

## Known issues

- **Hot reload:** connections belong to the dylib generation that opened them. After a reload
  the old generation's stdio servers keep running until the instance stops. Development only.
- **Instance shutdown:** the platform has no shutdown hook (no signal handling, no unload
  callback in flowlang or the host), so stdio servers aren't stopped explicitly. They get EOF on
  stdin when the instance exits, which ends any MCP server that follows the spec; on Windows the
  Job Object ends the whole tree. On Linux/macOS a server that ignores stdin closing would keep
  running.
- An OAuth client that registered dynamically and got a client secret back (rare for native
  apps) loses that secret on restart; refresh would then fail and the server shows "Sign in
  again".

## Process issues

- `cargo test --test mcp` doesn't build examples. `fake_bin()` builds `fake_mcp` when it is
  missing or older than its source; a nested cargo build relinks the library (~30 s), so it isn't
  run otherwise.
- `new_id()` needs the server's globals: a unit test that reaches it panics ("Heap::incr:
  Invalid index 0"). The vault uses its own `rand_hex()`.
- rmcp's `RunningService::is_closed()` stays false when the service loop ends by itself; the
  check is `peer().is_transport_closed()`.
- A generated command function shadows an imported helper with the same name (`connect`,
  `tools`, `call`, `oauth_start`): call the helper by its full path.
- My Checkpoint A note that `nb.py upsert` reports success on a failed compile was wrong:
  `upsert_command` answers `status: "err"` (`kind: "compile_error"`) and `nb.py` exits 1. No fix
  needed.
