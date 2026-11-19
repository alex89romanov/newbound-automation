# Security

What Automations can do, who can use it, where its secrets live, and what was not tested.
Read this before installing it anywhere.

**Release gate.** Automations runs programs and holds credentials. Until the Newbound core
security changes it depends on are released, install it only on disposable test instances: not
on an instance other people can reach, and not on a real peer.

## Who can do what

- **Admins only.** Every command of the `automations` library is admin-only (empty readers),
  except the two below. A signed-in user who isn't in the `admin` group gets `UNAUTHORIZED` from
  every route (`/automations/<cmd>`, `/app/exec`, the WebSocket). The page itself sends a
  non-admin to the sign-in page.
- **Two anonymous entry points.**
  - `webhook`: starts a webhook automation (below).
  - `mcp_oauth_callback`: where an OAuth provider sends the browser back after an admin signs in
    to a remote MCP server. It accepts only the `state` of a sign-in this instance started, from the
    same browser session, within 10 minutes, once (kept in memory only). The tokens it gets go to the
    vault.
- **Peers.** A step with `peer` runs on that machine through the Peers app, as a command call from
  this instance. The other machine runs it only if it gave this instance's device the `admin`
  group (Security → Connected devices). Give that group only to machines you control.
- **The test helpers.** The `automations.test` control (`echo`, `fail`, `sleep`, `big`, `flaky`,
  `ping`) is admin-only and exists for the tests; it ships in the library.

## Where secrets live

- **The vault.** Secrets are kept in `runtime/automations/vault.json`, each one encrypted with
  XChaCha20-Poly1305 under one 256-bit key; the secret's name is bound to its ciphertext. The key
  is kept in the OS keychain (macOS Keychain, Windows Credential Manager, the Secret Service on
  Linux) when one works, otherwise in `runtime/automations/vault.key`. The page's Credentials tab
  says which. Set `NEWBOUND_AUTOMATIONS_KEY_STORE=file` (or `keychain`) before the first secret
  to choose. A key that can't be read fails every vault call; the vault never switches by itself.
- **No command returns a value.** The vault's commands list names, kinds, notes and where each
  name is used. Only the engine reads values, just before a step runs.
- **Masking.** A step names a secret as `{{secret:name}}`. Every value that goes into a step is
  masked wherever it could come back: run records, step inputs and outputs, the step's `.log`,
  live output events, error messages, and HTTP replies. A masked value reads `••••(name)`. Plain,
  base64, base64url and URL-encoded copies of a value were searched for in every answer, event
  and file of a test instance after using it in every kind of step, and in both repos' history;
  none was found (QA S3).
- **Files.** On Unix, `runtime/automations` is mode 700 and the vault files 600. On Windows the
  folder keeps the permissions of the Newbound folder it is in: put Newbound in a folder only its
  account can read.

## Webhooks

- A webhook automation's URL is `/automations/webhook?id=<id>`. The caller also sends the token,
  in the `X-Automations-Token` header (or `token=` in the query; prefer the header, since query
  strings end up in proxy and server logs).
- The token is shown once, when the automation is saved or the token regenerated; only its
  SHA-256 is stored. It's compared in constant time.
- Every refusal (unknown id, wrong or missing token, a disabled or non-webhook automation, a
  method not allowed, a bad id) answers the same `404 Not found`, byte for byte, so the URL can't
  be used to find automations. Bodies over 1 MB answer `413`.
- What a caller can do: start that one automation with its body, query and headers as
  `{{trigger.…}}` data. Templates insert that data as text; it can't name a secret or change a
  step. A script step that passes webhook data to a shell should use it as an environment
  variable (as the examples do), never paste it into the script text.

## What steps can do

- **Script steps** run a program or script as the account Newbound runs as, with that account's
  full rights. Never run Newbound as root or Administrator (every result says `as_root: true` when
  it does). `docs/scripts.md` shows how to allow one privileged command safely. Each script runs
  in its own process group (a Job Object on Windows); cancel and timeouts end the whole tree, and
  scripts left running when Newbound stopped are ended at its next start when they can be
  identified for certain.
- **HTTP steps** can call any URL this machine can reach, including the local network.
- **MCP servers.** A local (stdio) server is a program Newbound starts and keeps running, as its
  account, with the environment you give it (values can come from the vault). Treat adding one
  like installing a program. A remote server is reached over HTTP, with a token or an OAuth
  sign-in kept in the vault. Before each call the tool's schema is checked against the
  fingerprint saved with the step: a tool that changed is refused until the automation is saved
  again.
- **Command steps** call any Newbound command with this instance's admin rights.

## Not tested

- The macOS Keychain and the Windows Credential Manager (Linux and the file key store were).
- Windows: Job Objects, PowerShell and cmd scripts, and the folder permissions.
- A Raspberry Pi (32-bit builds don't build yet).
- A real OAuth provider (a local fake was used) and real remote MCP servers.
- Peers over a real network (two instances in an isolated network namespace were).
