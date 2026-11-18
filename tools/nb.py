#!/usr/bin/env python3
"""Drive a disposable Newbound instance from the command line.

    python3 tools/nb.py <instance-dir> call <lib> <ctl> <cmd> '<json params>'
    python3 tools/nb.py <instance-dir> get '/automations/list'
    python3 tools/nb.py <instance-dir> new-admin
    python3 tools/nb.py <instance-dir> make-instance <worktree> <http port> [host dir]

`call` logs in as the QA admin and runs the command through /app/exec (POST,
so long params such as code bodies stay out of URLs and logs). Commands that
need a running server (dev.code.add_library, dev.editcontrol.publishapp,
dev.dev.materialize_apps, ...) go this way; plain store edits can also use
`newbound exec` from the instance directory.

`new-admin` writes users/admin.properties with a fresh random password and
stores it in runtime/qa/accounts.properties (mode 600). Run it before the
instance's first start. The password is never printed.

Standard library only; runs on Linux, macOS, Windows and the Pi.
"""
import http.cookiejar
import json
import os
import secrets
import sys
import urllib.parse
import urllib.request
from pathlib import Path


def props(path):
    out = {}
    if path.is_file():
        for line in path.read_text().splitlines():
            if "=" in line and not line.lstrip().startswith("#"):
                k, v = line.split("=", 1)
                out[k.strip()] = v.strip()
    return out


def record(inst, lib, rid):
    # The store shards a record id into four 4-character folders, '_'-padded.
    padded = (rid + "_" * 16)[:16]
    p = inst / "data" / lib
    for i in range(4):
        p = p / padded[i * 4:i * 4 + 4]
    return json.loads((p / rid).read_text())


def command_id(inst, lib, ctl, cmd):
    controls = record(inst, lib, "controls")["data"]["list"]
    cid = next((c["id"] for c in controls if c["name"] == ctl), None)
    if not cid:
        sys.exit(f"no control {lib}.{ctl}")
    cmds = record(inst, lib, cid)["data"].get("cmd", [])
    hit = next((c["id"] for c in cmds if c["name"] == cmd), None)
    if not hit:
        sys.exit(f"no command {lib}.{ctl}.{cmd}")
    return hit


def opener(inst):
    cfg = props(inst / "config.properties")
    acct = props(inst / "runtime" / "qa" / "accounts.properties")
    if "admin_password" not in acct:
        sys.exit("no runtime/qa/accounts.properties admin_password; run new-admin first")
    base = f"http://127.0.0.1:{cfg.get('http_port', '0')}"
    jar = http.cookiejar.CookieJar()
    op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar))
    op.open(base + "/app/login", urllib.parse.urlencode(
        {"user": "admin", "pass": acct["admin_password"]}).encode(), timeout=30).read()
    return base, op


CORE_LIBS = ["app", "dev", "peer", "security"]


def make_instance(inst, worktree, port, host):
    """A disposable instance dir: the host's core store and shipped runtime
    files (never its botd.properties: those hold the host's identity keys),
    plus links to the worktree's store and crate."""
    import shutil
    host = Path(host).resolve()
    worktree = Path(worktree).resolve()
    if inst.exists():
        sys.exit(f"{inst} already exists; remove it first")
    if not (worktree / "data" / "automations" / "meta.json").is_file():
        sys.exit(f"{worktree} is not an automations worktree")
    if not (host / "target" / "release").is_dir():
        sys.exit(f"{host} has no release build")
    (inst / "data").mkdir(parents=True)
    for lib in CORE_LIBS:
        shutil.copytree(host / "data" / lib, inst / "data" / lib, symlinks=False)
        rt = inst / "runtime" / lib
        rt.mkdir(parents=True)
        shutil.copy2(host / "runtime" / lib / "app.properties", rt / "app.properties")
        if (host / "runtime" / lib / "src").is_dir():
            shutil.copytree(host / "runtime" / lib / "src", rt / "src")
    shutil.copytree(host / "html", inst / "html")
    os.symlink(worktree / "data" / "automations", inst / "data" / "automations",
               target_is_directory=True)
    os.symlink(worktree / "automations", inst / "automations", target_is_directory=True)
    p2p = port + 10
    (inst / "config.properties").write_text(
        "headless=true\n"
        "http_address=127.0.0.1\n"
        f"http_port={port}\n"
        f"p2p_port={p2p}\n"
        "security=on\n"
        "sessiontimeoutmillis=28800000\n"
        "default_app=app\n"
        "apps=app,dev,security\n"
        f"machineid={inst.name}\n")
    print(f"made {inst}: http {port}, p2p {p2p}, store+crate -> {worktree}")


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    inst = Path(sys.argv[1]).absolute()
    verb = sys.argv[2]
    if verb == "make-instance":
        if len(sys.argv) < 5:
            sys.exit("make-instance <worktree> <http port> [host dir]")
        host = sys.argv[5] if len(sys.argv) > 5 else "/home/gm/Desktop/nb-auto-host"
        make_instance(inst, sys.argv[3], int(sys.argv[4]), host)
        return
    if verb == "new-admin":
        users = inst / "users"
        users.mkdir(exist_ok=True)
        pw = secrets.token_urlsafe(24)
        (users / "admin.properties").write_text(
            f"displayname=Admin\ngroups=admin\npassword={pw}\n")
        qa = inst / "runtime" / "qa"
        qa.mkdir(parents=True, exist_ok=True)
        f = qa / "accounts.properties"
        f.write_text(f"admin_user=admin\nadmin_password={pw}\n")
        try:
            os.chmod(f, 0o600)
            os.chmod(users / "admin.properties", 0o600)
        except OSError:
            pass  # Windows: the user profile ACL protects it
        print("admin account written (password in runtime/qa/accounts.properties)")
        return
    base, op = opener(inst)
    if verb == "get":
        print(op.open(base + sys.argv[3], timeout=600).read().decode())
    elif verb == "call":
        lib, ctl, cmd = sys.argv[3:6]
        args = sys.argv[6] if len(sys.argv) > 6 else "{}"
        json.loads(args)  # refuse bad JSON before sending
        body = urllib.parse.urlencode(
            {"lib": lib, "id": command_id(inst, lib, ctl, cmd), "args": args}).encode()
        print(op.open(base + "/app/exec", body, timeout=600).read().decode())
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
