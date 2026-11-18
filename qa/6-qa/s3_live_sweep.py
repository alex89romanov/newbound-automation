#!/usr/bin/env python3
"""6-QA S3 on a long-lived test instance (not a harness instance).

    python3 qa/6-qa/s3_live_sweep.py <instance-dir> <repo> [<repo> ...]

Makes a throwaway secret (kept in memory only, never printed or written by
this script), stores it in the instance's vault, runs an automation that
uses it in a script's environment and output, an HTTP step's URL, header
and body (to a local fake chat server on 127.0.0.1) and a command step,
then looks for the value (plain, base64, base64url, URL-encoded) in:

  - every file under the instance folder, following its links (so the
    store and crate of the worktree it points at are covered too; build
    output under target/ is skipped),
  - every API answer about the run,
  - the full history of every repo given (all refs, the stash, and the
    working tree).

Prints counts and file names only. Leaves the automation and its run on
the instance; deletes the secret from the vault at the end. Exit 1 on any
hit. Standard library only (any OS with git on PATH).
"""
import base64
import http.server
import importlib.util
import json
import os
import secrets
import subprocess
import sys
import threading
import time
import urllib.parse
from pathlib import Path

HERE = Path(__file__).resolve()
spec = importlib.util.spec_from_file_location("nb", HERE.parents[2] / "tools" / "nb.py")
nb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(nb)


def forms(v):
    b = v.encode()
    return {
        "plain": b,
        "base64": base64.b64encode(b),
        "base64url": base64.urlsafe_b64encode(b).rstrip(b"="),
        "url-encoded": urllib.parse.quote(v, safe="").encode(),
    }


def hits_in(data, fs):
    return [name for name, n in fs.items() if n in data]


def main():
    inst = Path(sys.argv[1]).resolve()
    repos = [Path(p).resolve() for p in sys.argv[2:]]
    base, op = nb.opener(inst)

    def post(path, fields):
        body = urllib.parse.urlencode(fields).encode() + b"&"  # see nb.py: ends the form body
        return json.loads(op.open(base + path, body, timeout=120).read())

    def exec_cmd(ctl, cmd, args):
        cid = nb.command_id(inst, "automations", ctl, cmd)
        return post("/app/exec", {"lib": "automations", "id": cid, "args": json.dumps(args)})

    got = []

    class Fake(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            n = int(self.headers.get("Content-Length", "0"))
            got.append((self.requestline, str(self.headers), self.rfile.read(n)))
            self.send_response(200)
            self.send_header("Content-Length", "2")
            self.end_headers()
            self.wfile.write(b"ok")

        def log_message(self, *a):
            pass

    srv = http.server.HTTPServer(("127.0.0.1", 0), Fake)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    port = srv.server_address[1]

    value = "Qa" + secrets.token_hex(10) + "+/=" + secrets.token_hex(6)
    fs = forms(value)
    name = "s3_live_" + secrets.token_hex(3)
    r = exec_cmd("vault", "set", {"name": name, "kind": "token", "value": value, "note": "6-QA S3 sweep", "nn_sessionid": ""})
    assert r.get("status") == "ok", r.get("msg")

    automation = {"name": "S3 live sweep", "steps": [
        {"id": "s1", "kind": "script", "params": {"shell": "sh",
            "script": 'echo "t=$T"\necho "e=$T" >&2\nprintf %s "$T" | base64',
            "env": {"T": "{{secret:%s}}" % name}}},
        {"id": "s2", "kind": "http", "params": {"method": "POST",
            "url": "http://127.0.0.1:%d/hook/{{secret:%s}}" % (port, name),
            "headers": {"X-Key": "{{secret:%s}}" % name},
            "json": {"k": "{{secret:%s}}" % name, "out": "{{steps.s1.output.stdout}}"}}},
        {"id": "s3", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
            "params": {"value": "v {{secret:%s}}" % name}}}]}
    r = post("/automations/save", {"automation": json.dumps(automation), "regenerate_token": "false"})
    assert r.get("status") == "ok", r.get("msg")
    aid = r["data"]["id"]
    rid = post("/automations/run_now", {"id": aid, "data": ""})["data"]["id"]
    for _ in range(300):
        run = exec_cmd("runs", "get", {"run": rid})
        if run["data"]["status"] not in ("running", "queued"):
            break
        time.sleep(0.2)
    status = run["data"]["status"]
    reached = len(got) == 1 and value.encode() in got[0][1].encode()

    answers = [json.dumps(run), json.dumps(exec_cmd("runs", "log", {"run": rid, "step": "s1", "offset": None, "limit": None})),
               json.dumps(exec_cmd("runs", "list", {"automation": None, "status": None, "limit": 500, "before": None})),
               json.dumps(exec_cmd("vault", "list", {}))]
    bad = []
    for a in answers:
        bad += ["API answer (%s)" % f for f in hits_in(a.encode(), fs)]

    # Every file of the instance, links followed; target/ is build output.
    seen = set()
    nfiles = 0
    for root, dirs, files in os.walk(inst, followlinks=True):
        real = os.path.realpath(root)
        if real in seen:
            dirs[:] = []
            continue
        seen.add(real)
        dirs[:] = [d for d in dirs if d not in ("target", ".git")]
        for f in files:
            p = Path(root) / f
            try:
                data = p.read_bytes()
            except OSError:
                continue
            nfiles += 1
            bad += ["%s (%s)" % (p, h) for h in hits_in(data, fs)]

    # Repo history: every patch on every ref, the stash, the working tree.
    for repo in repos:
        logp = subprocess.run(["git", "-C", str(repo), "log", "--all", "-p", "--format=%H"], capture_output=True).stdout
        stash = subprocess.run(["git", "-C", str(repo), "stash", "list", "-p"], capture_output=True).stdout
        tree = subprocess.run(["git", "-C", str(repo), "grep", "-I", "-F", "-l", "-e", value], capture_output=True).stdout
        bad += ["%s history (%s)" % (repo, h) for h in hits_in(logp + stash, fs)]
        if tree.strip():
            bad.append("%s working tree" % repo)
        print("repo %s: %d bytes of history patches checked" % (repo, len(logp)))

    r = exec_cmd("vault", "delete", {"name": name, "force": True})
    print("run %s: %s; fake chat got %d request(s), secret header reached it: %s" % (rid, status, len(got), reached))
    print("instance files checked: %d; API answers: %d" % (nfiles, len(answers)))
    print("vault entry removed: %s" % (r.get("status") == "ok"))
    if status != "ok" or not reached:
        print("FAIL: the run did not use the secret as expected")
        sys.exit(1)
    if bad:
        print("FAIL: %d hit(s):" % len(bad))
        for b in bad:
            print("  " + b)
        sys.exit(1)
    print("S3 live sweep: no hits")


if __name__ == "__main__":
    main()
