#!/usr/bin/env python3
"""6-QA Q5 on a long-lived test instance: session 5's conn_fakesvc connector with a vault credential.

    python3 q5.py <instance> <worktree> <fakesvc.py> <repo>...

Starts FakeSvc (session 5's fixture) on a free local port; its token is read from a 600 file
in a temp folder and kept in memory, never printed. Stores it in the vault as `fakesvc`, runs an
automation whose command steps call conn_fakesvc.api.create_item and list_items with
{{secret:fakesvc}} and whose script step prints it from env, then checks the run record, the
.log and runs.log show ••••(fakesvc), and sweeps the instance and the repos' history for the
value (plain, base64, base64url, URL-encoded). Deletes the credential and stops FakeSvc at the end.
"""
import base64, importlib.util, json, os, socket, subprocess, sys, tempfile, time, urllib.parse
from pathlib import Path

inst, wt, fake = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve()
repos = [Path(p).resolve() for p in sys.argv[4:]]
spec = importlib.util.spec_from_file_location("nb", wt / "tools" / "nb.py")
nb = importlib.util.module_from_spec(spec); spec.loader.exec_module(nb)
base, op = nb.opener(inst)
results = []


def check(ok, what):
    results.append((bool(ok), what))
    print(("PASS " if ok else "FAIL ") + what)


def post(path, fields):
    return json.loads(op.open(base + path, urllib.parse.urlencode(fields).encode() + b"&", timeout=120).read())


def ex(lib, ctl, cmd, args):
    cid = nb.command_id(inst, lib, ctl, cmd)
    return post("/app/exec", {"lib": lib, "id": cid, "args": json.dumps(args)})


s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
tmp = tempfile.mkdtemp(prefix="qa6-q5-")
tokfile = Path(tmp) / "token"
svc = subprocess.Popen([sys.executable, str(fake), str(port), str(tokfile)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    for _ in range(100):
        if tokfile.exists() and tokfile.read_text():
            break
        time.sleep(0.1)
    TOKEN = tokfile.read_text()
    forms = {"plain": TOKEN, "base64": base64.b64encode(TOKEN.encode()).decode(),
             "base64url": base64.urlsafe_b64encode(TOKEN.encode()).decode().rstrip("="),
             "url-encoded": urllib.parse.quote(TOKEN, safe="")}
    def hits(text):
        return [k for k, v in forms.items() if v in text]

    r = ex("automations", "vault", "set", {"name": "fakesvc", "kind": "token", "value": TOKEN, "note": "6-QA Q5 FakeSvc token", "nn_sessionid": ""})
    check(r.get("status") == "ok", "fakesvc stored in the vault")
    cat = json.dumps(post("/automations/catalog", {}))
    check("conn_fakesvc" in cat and "create_item" in cat, "conn_fakesvc's commands are in automations.catalog")

    u = f"http://127.0.0.1:{port}"
    a = {"name": "Q5 FakeSvc", "steps": [
        {"id": "s1", "name": "Create an item", "kind": "command", "params": {"lib": "conn_fakesvc", "ctl": "api", "cmd": "create_item",
            "params": {"base_url": u, "token": "{{secret:fakesvc}}", "title": "from 6-QA Q5"}}},
        {"id": "s2", "name": "List items", "kind": "command", "params": {"lib": "conn_fakesvc", "ctl": "api", "cmd": "list_items",
            "params": {"base_url": u, "token": "{{secret:fakesvc}}", "limit": None}}},
        {"id": "s3", "name": "Print it", "kind": "script", "params": {"shell": "sh", "script": 'echo "token=$T"', "env": {"T": "{{secret:fakesvc}}"}}}]}
    r = post("/automations/save", {"automation": json.dumps(a), "regenerate_token": "false"})
    check(r.get("status") == "ok", "automation saved")
    aid = r["data"]["id"]
    rid = post("/automations/run_now", {"id": aid, "data": ""})["data"]["id"]
    for _ in range(300):
        run = ex("automations", "runs", "get", {"run": rid})["data"]
        if run["status"] not in ("running", "queued"):
            break
        time.sleep(0.2)
    steps = run["steps"]
    check(run["status"] == "ok", "the run is ok: " + ", ".join(f"{x['id']} {x['status']}" for x in steps))
    s1, s2, s3 = steps
    check(s1["input"]["params"]["token"] == "••••(fakesvc)", "step 1 input shows token ••••(fakesvc)")
    check(s2["input"]["params"]["token"] == "••••(fakesvc)", "step 2 input shows token ••••(fakesvc)")
    titles = [i.get("title") for i in (s2.get("output", {}).get("data", {}).get("items") or s2.get("output", {}).get("items") or [])]
    check("from 6-QA Q5" in titles, "FakeSvc accepted the token: step 2 lists the item step 1 created (it answers 401 to any other token)")
    check("token=••••(fakesvc)" in s3["output"]["stdout"], "script stdout shows token=••••(fakesvc)")
    log = (inst / "runtime" / "automations" / "runs" / aid / rid / "s3.log").read_text()
    check("token=••••(fakesvc)" in log, "the step's .log shows token=••••(fakesvc)")
    rl = json.dumps(ex("automations", "runs", "log", {"run": rid, "step": "s3", "offset": None, "limit": None}), ensure_ascii=False)
    check("token=••••(fakesvc)" in rl, "runs.log shows token=••••(fakesvc)")
    whole = json.dumps(run, ensure_ascii=False) + rl + json.dumps(ex("automations", "vault", "list", {}))
    check(not hits(whole), "no form of the value in the run record, runs.log or vault.list")

    # S3 with this value: every instance file (links followed; build output skipped) and repo history.
    seen, n, bad = set(), 0, []
    for root, dirs, files in os.walk(inst, followlinks=True):
        real = os.path.realpath(root)
        if real in seen:
            dirs[:] = []; continue
        seen.add(real)
        dirs[:] = [d for d in dirs if d not in ("target", ".git")]
        for f in files:
            try:
                data = (Path(root) / f).read_bytes().decode("latin-1")
            except OSError:
                continue
            n += 1
            bad += ["%s (%s)" % (Path(root) / f, h) for h in hits(data)]
    for repo in repos:
        logp = subprocess.run(["git", "-C", str(repo), "log", "--all", "-p", "--format=%H"], capture_output=True).stdout.decode("latin-1")
        stash = subprocess.run(["git", "-C", str(repo), "stash", "list", "-p"], capture_output=True).stdout.decode("latin-1")
        tree = subprocess.run(["git", "-C", str(repo), "grep", "-I", "-F", "-l", "-e", TOKEN], capture_output=True).stdout
        bad += ["%s history (%s)" % (repo, h) for h in hits(logp + stash)]
        if tree.strip():
            bad.append("%s working tree" % repo)
        print("repo %s: %d bytes of history checked" % (repo.name, len(logp)))
    check(not bad, "S3 sweep with the fakesvc value: %d instance files, %d repos, hits: %s" % (n, len(repos), bad[:5]))
    print("run", rid, "automation", aid)
finally:
    try:
        r = ex("automations", "vault", "delete", {"name": "fakesvc", "force": True})
        print("fakesvc removed from the vault:", r.get("status") == "ok")
    except Exception as e:
        print("vault delete failed:", e)
    svc.terminate()
    tokfile.unlink(missing_ok=True); os.rmdir(tmp)
print("Q5: %d/%d" % (sum(ok for ok, _ in results), len(results)))
sys.exit(0 if all(ok for ok, _ in results) else 1)
