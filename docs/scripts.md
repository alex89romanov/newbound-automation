# Script and HTTP steps

A **script step** runs a program or a script on the machine that runs the step: this instance, or
another peer when the step sets `peer`. An **HTTP step** makes one HTTP request. Both are
admin-only commands (`automations.scripts.run`, `automations.http.request`) that the engine calls
for `script` and `http` steps.

## What a script step does, on every OS

1. **The script goes to a file, never on a command line.** The text is written to
   `runtime/automations/tmp/<random>/script.<ext>` (folder mode 700 on Unix), the shell runs that
   file, and the folder is deleted afterwards, also after a failure, a timeout or a cancel. So
   quotes, `$`, backticks and non-ASCII text arrive exactly as written, and long scripts don't hit
   the Windows command-line limit.
2. **Stdin is closed.** Unless the step gives `stdin` text, the script's standard input is empty
   and closed from the start. Anything that asks a question (`read`, a `[y/N]` prompt, a password
   prompt) gets end-of-input at once and fails instead of hanging until the timeout.
3. **Timeouts kill the whole tree.** Default 300 s, at most 86 400 s (24 h). On timeout or
   cancel, every process the script started is stopped, not only the shell: on Linux, macOS and
   the Pi the script runs in its own process group, which gets `SIGTERM` and, 5 s later,
   `SIGKILL`; on Windows it runs in a Job Object that is terminated.
4. **Nothing is left behind.** When the script ends, anything it left running in its process
   group (Unix) or job (Windows) is stopped the same way. To start something that must keep
   running, use the OS service manager (`systemctl start`, `launchctl kickstart`, `sc start`),
   not `&` or `nohup` in a step.
5. **Output.** Stdout and stderr are read as they arrive. The step's result keeps the first and
   the last 512 KB of each, with `… N bytes cut …` in between; the full output goes to the run's
   `<step>.log` file, one whole line at a time: stdout and stderr never mix inside a line, and
   stderr lines start with `[stderr] ` (a line longer than 64 KB is split into several). While a step runs, the page sees the last 2 KB every second.
6. **Environment.** The script gets Newbound's environment plus the step's `env`, and
   `NEWBOUND_AUTOMATION_RUN` / `NEWBOUND_AUTOMATION_STEP`.
7. **Secrets.** Prefer passing a secret as an environment variable
   (`"env": {"API_TOKEN": "{{secret:api}}"}`, then `$API_TOKEN` in the script) over writing it into
   the script text. Every secret the step uses is masked as `••••` in the result, the log and the
   live output, including its base64 and URL-encoded forms.
8. **Result.** `ok` is true only for exit code 0 without a timeout or cancel. A script that fails
   is a result (`ok: false`, its `exit_code`, `stderr`), not an error. The step can't run at all
   (unknown shell, shell not installed, missing working folder) only with a sentence saying why.

The working folder is `runtime/automations/work/` unless the step sets `cwd` (which must exist).

## Shells per OS

`shell` is one of `default`, `sh`, `bash`, `zsh`, `pwsh`, `powershell`, `cmd`, `python`, or
`none` (run `argv` directly: a program and its arguments, with no shell, so nothing is expanded,
globbed or interpreted). Shells are looked up on the `PATH` Newbound runs with (no fixed paths:
NixOS has no `/bin/bash`). `automations.scripts.shells` lists what a machine has, with versions.

| OS | `default` | How the script runs | Notes |
|---|---|---|---|
| Linux, NixOS, Raspberry Pi | `sh` | `sh <file>` (`bash`/`zsh` the same) | `sh` is dash on Debian, Ubuntu and Raspberry Pi OS, not bash: use `shell: bash` for bash syntax. On NixOS, programs live under `/run/current-system/sw/bin`; a systemd service's `PATH` is short, so set it in the service if a step can't find a program. |
| macOS | `sh` | `sh <file>` | `zsh` and an old bash 3.2 come with macOS. Under launchd `PATH` is only `/usr/bin:/bin:/usr/sbin:/sbin`: Homebrew programs (`/opt/homebrew/bin`, e.g. `pwsh`) are found only if Newbound's `PATH` includes them. |
| Windows | `powershell` (`pwsh` if Windows PowerShell is missing) | `powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File <file>.ps1` | Windows PowerShell 5.1 is on every Windows; PowerShell 7 (`pwsh`) is optional. The `.ps1` file is UTF-8 with a byte-order mark so 5.1 reads non-ASCII text correctly. The execution-policy bypass applies to this one process only. `cmd` scripts run as `cmd /d /s /c "<file>.cmd"`, written with CRLF line endings; keep them ASCII (or start with `chcp 65001`). No console window opens. |
| any | | `python3 -I <file>` (else `python`) | `-I`: isolated mode, ignores `PYTHON*` variables and the user's site-packages. |

`cmd` exists only on Windows; asking for it elsewhere, or for any shell a machine doesn't have,
gives a sentence such as *"bash isn't installed on pi4 (Linux on a Raspberry Pi). Use sh, or
install bash."*

## Privileged commands, safely

**Never run Newbound as root or as Administrator.** Script steps run as the user Newbound runs as,
with that user's rights, and an admin of the instance (or of a peer that trusts it) can make a
step run anything. Running Newbound as root would turn every automation, and every mistake in
one, into full control of the machine. When Newbound does run as root, every result says
`as_root: true`, so the editor can warn.

When an automation needs one privileged action, allow exactly that action and nothing else:

**sudo, one exact command (Linux, macOS, Pi).** As an administrator, run `sudo visudo -f
/etc/sudoers.d/newbound` and add one line per command, with the full path (`command -v systemctl`
shows it) and the exact arguments:

```
newbound ALL=(root) NOPASSWD: /usr/bin/systemctl restart nginx.service
```

The step then runs it with `-n` (never prompt):

```sh
sudo -n /usr/bin/systemctl restart nginx.service
```

Without `-n`, sudo would try to ask for a password; stdin is closed, so it fails at once rather
than hanging, but `-n` makes the error clear ("a password is required"). Never allow a shell, an
editor, a wildcard (`*`), or a script the Newbound user can write to: each of those gives full
root. On NixOS, put the rule in `configuration.nix` instead of `/etc/sudoers.d`:

```nix
security.sudo.extraRules = [{
  users = [ "newbound" ];
  commands = [{ command = "/run/current-system/sw/bin/systemctl restart nginx.service"; options = [ "NOPASSWD" ]; }];
}];
```

**polkit, for systemd units (Linux).** To let the Newbound user restart one service without sudo,
add `/etc/polkit-1/rules.d/50-newbound.rules` (on NixOS: `security.polkit.extraConfig`):

```js
polkit.addRule(function (action, subject) {
  if (action.id == "org.freedesktop.systemd1.manage-units" &&
      action.lookup("unit") == "nginx.service" &&
      action.lookup("verb") == "restart" &&
      subject.user == "newbound") {
    return polkit.Result.YES;
  }
});
```

The step then runs `systemctl restart nginx.service`.

**Windows.** An administrator creates a scheduled task that does the one privileged action ("Run
with highest privileges"), and gives the Newbound user permission to run that task; the step runs
`schtasks /Run /TN "Newbound\Restart nginx"`. Windows has no equivalent of `sudo -n` for a
normal process, and a UAC prompt can't appear for a step.

## HTTP steps

`automations.http.request` sends `GET`, `POST`, `PUT`, `PATCH`, `DELETE` or `HEAD` to an `http` or
`https` URL (no `file:`, `data:` or other schemes), with `headers`, a `query` object (URL-encoded
and appended) and at most one of `json`, `body` (text) or `form`. TLS certificates are always
checked; there is no setting to turn that off. Redirects are followed up to 5 times, and an
`Authorization` header is never sent on to another host. The result has `http_status`, the
response headers (lower-case names), `body_text` (the first 1 MB, with a note when the body was
longer) and `json` when the body is JSON. `ok` is true for 200–299 unless the step lists the
status codes it expects (`"expect": [200, 404]`). A network failure (no DNS, connection refused,
TLS, timeout; default timeout 30 s, at most 600 s) is `ok: false` with a sentence. Requests to
`localhost` and private network addresses are allowed: reaching machines on your own network is
part of the point.
