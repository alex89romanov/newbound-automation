#!/usr/bin/env python3
"""QA fixtures on a disposable instance for the 6-QA alignment audit.

    python3 fixtures.py <instance> <worktree>

Throwaway secrets (generated, never printed). Prints the ids it made as JSON.
"""
import importlib.util, json, secrets, sys, time, urllib.parse
from pathlib import Path

inst = Path(sys.argv[1]).resolve()
wt = Path(sys.argv[2]).resolve()
spec = importlib.util.spec_from_file_location("nb", wt / "tools" / "nb.py")
nb = importlib.util.module_from_spec(spec); spec.loader.exec_module(nb)
base, op = nb.opener(inst)


def post(path, fields):
    body = urllib.parse.urlencode(fields).encode() + b"&"
    return json.loads(op.open(base + path, body, timeout=120).read())


def ex(ctl, cmd, args):
    cid = nb.command_id(inst, "automations", ctl, cmd)
    r = post("/app/exec", {"lib": "automations", "id": cid, "args": json.dumps(args)})
    assert r.get("status") == "ok", (ctl, cmd, r.get("msg"))
    return r


EXIST = None


def save(a):
    global EXIST
    if EXIST is None:
        EXIST = {x["name"]: x["id"] for x in json.loads(op.open(base + "/automations/list", timeout=60).read())["data"]}
    if a["name"] in EXIST:
        return EXIST[a["name"]]
    r = post("/automations/save", {"automation": json.dumps(a), "regenerate_token": "false"})
    assert r.get("status") == "ok", (a["name"], r.get("msg"), r.get("problems"))
    return r["data"]["id"]


def run_now(aid, data=""):
    return post("/automations/run_now", {"id": aid, "data": data})["data"]["id"]


def wait(rid, t=60):
    for _ in range(t * 5):
        r = ex("runs", "get", {"run": rid})["data"]
        if r["status"] not in ("running", "queued"):
            return r
        time.sleep(0.2)
    return r


out = {}
for name, kind, note in [("pg_password", "password", "Postgres on the NAS"), ("chat_hook", "token", "Team chat incoming webhook"),
                         ("github_token_for_the_release_pipeline_and_mirror", "token", "A long name, to see it wrap"),
                         ("api_header", "header", "")]:
    ex("vault", "set", {"name": name, "kind": kind, "value": "Qa" + secrets.token_hex(12), "note": note, "nn_sessionid": ""})

have = {x["name"]: x["id"] for x in ex("mcp", "servers", {})["servers"]}


def add_server(sv):
    if sv["name"] in have:
        return have[sv["name"]]
    return ex("mcp", "add_server", {"server": sv, "nn_sessionid": ""})["id"]


fake = str(wt / "automations" / "target" / "release" / "examples" / "fake_mcp")
srv = add_server({"name": "Fake tools", "transport": "stdio", "command": fake, "args": ["stdio"]})
dead = add_server({"name": "QA remote", "transport": "http", "url": "http://127.0.0.1:9/mcp/a/rather/long/path/to/see/how/the/row/handles/it"})
xss = add_server({"name": "<img src=x onerror=window.__xss=1>", "transport": "stdio", "command": fake, "args": ["stdio"]})
for s in (srv, xss):
    ex("mcp", "connect", {"id": s})
try:
    ex("mcp", "connect", {"id": dead})
except AssertionError:
    pass
tools = ex("mcp", "tools", {"server": srv, "refresh": True})["tools"]
fp = [t for t in tools if t["name"] == "echo"][0]["fingerprint"]
out["servers"] = {"fake": srv, "dead": dead, "xss": xss}

backup = save({"name": "Nightly backup", "description": "Dumps the database, copies it to the NAS and tells the team chat.",
    "trigger": {"kind": "schedule", "every": {"n": 1, "unit": "days"}, "at": "02:00"}, "steps": [
        {"id": "s1", "name": "Dump the database", "kind": "script", "timeout_secs": 600, "params": {"shell": "sh",
            "script": "echo \"dumping with $PW\"\necho wrote backup ok", "env": {"PW": "{{secret:pg_password}}"}}},
        {"id": "s2", "name": "Only if it wrote something", "kind": "condition", "when": "{{steps.s1.output.stdout}}"},
        {"id": "s3", "name": "Ask the tool", "kind": "mcp", "params": {"server": srv, "tool": "echo",
            "args": {"message": "backup {{steps.s1.output.stdout}}"}, "fingerprint": fp}},
        {"id": "s4", "name": "Tell the chat", "kind": "http", "continue_on_error": True, "retries": 2, "params": {"method": "POST",
            "url": "http://127.0.0.1:9/services/{{secret:chat_hook}}", "headers": {"X-Trace": "nightly"},
            "json": {"text": "Backup done: {{steps.s1.output.stdout}}"}}},
        {"id": "s5", "name": "Log it", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo",
            "params": {"value": "{{steps.s3.output.structured.message}}"}}}]})
hook = save({"name": "Post to a chat", "trigger": {"kind": "webhook"}, "steps": [
    {"id": "s1", "name": "Post to the chat", "kind": "http", "params": {"method": "POST", "url": "http://127.0.0.1:9/{{secret:chat_hook}}",
        "json": {"text": "{{trigger.body.text}}"}}}]})
motion = save({"name": "Front door motion", "trigger": {"kind": "event", "app": "automations_test", "event": "ping",
    "match": {"camera": "front", "kind": "motion_begin"}}, "steps": [
    {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "{{trigger.data.zone}}"}}}]})
off = save({"name": "Weekly report (paused)", "enabled": False, "trigger": {"kind": "schedule", "every": {"n": 1, "unit": "weeks"}},
    "steps": [{"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]})
longname = save({"name": ("A very long automation name " + "that keeps going " * 11)[:199],
    "description": "A long description. " * 40,
    "trigger": {"kind": "schedule", "every": {"n": 2, "unit": "hours"}},
    "steps": [{"id": "s1", "kind": "script", "params": {"shell": "sh", "script": "printf '%s' " + "x" * 300 + "\necho /a/very/long/path/" + "segment/" * 40}}]})
xssa = save({"name": "<img src=x onerror=window.__xss=2>", "steps": [
    {"id": "s1", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": "<b>x</b>"}}}]})
failing = save({"name": "Disk check", "trigger": {"kind": "schedule", "every": {"n": 6, "unit": "hours"}}, "steps": [
    {"id": "s1", "name": "Check this machine", "kind": "script", "params": {"shell": "sh", "script": "df -h / >/dev/null\necho 'disk is 97% full' >&2\nexit 3"}},
    {"id": "s2", "name": "Never runs", "kind": "command", "params": {"lib": "automations", "ctl": "test", "cmd": "echo", "params": {"value": 1}}}]})
live = save({"name": "QA live", "steps": [{"id": "s1", "name": "Long job", "kind": "script", "timeout_secs": 7200,
    "params": {"shell": "sh", "script": "i=0\nwhile true; do i=$((i+1)); echo tick $i; sleep 2; done"}}]})
cancelme = save({"name": "Cancelled job", "steps": [{"id": "s1", "kind": "script", "params": {"shell": "sh", "script": "sleep 60"}}]})
out["automations"] = {"backup": backup, "hook": hook, "motion": motion, "off": off, "longname": longname, "xss": xssa,
                      "failing": failing, "live": live, "cancel": cancelme}

runs = {}
runs["backup"] = wait(run_now(backup))["id"]
runs["failing"] = wait(run_now(failing))["id"]
runs["longname"] = wait(run_now(longname))["id"]
runs["xss"] = wait(run_now(xssa))["id"]
r = run_now(cancelme); time.sleep(1.5); ex("engine", "cancel", {"run": r}); runs["cancelled"] = wait(r)["id"]
runs["live"] = run_now(live)
out["runs"] = runs
print(json.dumps(out, indent=1))
