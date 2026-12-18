#!/usr/bin/env python3
"""Docs checks for Automations. The rules behind them are in docs/VOICE.md.

1. Feature IDs. Every `AUTO-NN` in the guide is unique, has a row in the
   How-it-works test table, and keeps its line forever (a removed feature is
   marked *(retired)*, never deleted). Every test the table names still exists.
2. Prose. Each docs page the change touches has no em dashes and scores at
   most MAX_SCORE on the avoid-ai-writing detector.
3. Code without docs. A change to the code that leaves both docs pages alone
   needs a line "Docs: not needed (reason)" in the pull request. During the
   trial this only warns; DOCS_STRICT=1 makes it fail.

    python3 tools/docs_check.py --detector <avoid-ai-writing>/skills/avoid-ai-writing/scripts/detect.js
    python3 tools/docs_check.py --all ...      every page, no base needed

Usually run through tools/check.py, which also runs the design check and
finds the detector. Exit code 1 when a check fails. Needs git, and node for
the prose check. --no-slop skips only the detector score, with a warning
(for the pre-push hook on a machine without node or the pinned detector).
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

GUIDE = "docs/guide.md"
HOW = "docs/how-it-works.md"
PROSE = [GUIDE, HOW, "docs/VOICE.md"]
CODE = ("data/", "automations/src/")
# The beginner flow (N01-N12) is tested by the browser script in qa/7-beginner.
TEST_DIRS = ["automations/tests", "tests", "qa"]
PREFIX = "AUTO"
MAX_SCORE = 3

FEATURE = re.compile(r"^- `(%s-\d+)`" % PREFIX, re.M)
ROW = re.compile(r"^\| `(%s-\d+)` \|(.*)\|\s*$" % PREFIX, re.M)
# Automations names its tests in lower case (r01, t11); compare in upper case.
TEST_REF = re.compile(r"\b([A-Za-z]\d{2})\b")
# In test files: a label ("E07 no answer"), a function ("fn s02_...") or a
# range in a header ("S01-S08", "P01–P19").
TEST_NAME = re.compile(r"(?<![A-Za-z0-9])([A-Za-z])(\d{2})(?:\s*[-–]\s*[A-Za-z]?(\d{2}))?(?![0-9])")
OPT_OUT = re.compile(r"^\s*Docs:\s*not needed\b", re.I | re.M)

IN_CI = os.environ.get("GITHUB_ACTIONS") == "true"


class Report:
    def __init__(self):
        self.errors = 0
        self.lines = []

    def error(self, msg, path=None):
        self.errors += 1
        self._say("error", msg, path)

    def warn(self, msg, path=None):
        self._say("warning", msg, path)

    def ok(self, msg):
        print("ok: " + msg)
        self.lines.append("- ok: " + msg)

    def _say(self, level, msg, path):
        if IN_CI:
            where = " file=%s" % path if path else ""
            print("::%s%s::%s" % (level, where, msg))
        else:
            print("%s: %s%s" % (level, path + ": " if path else "", msg))
        self.lines.append("- **%s**: %s%s" % (level, path + ": " if path else "", msg))


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def at_base(base, path):
    try:
        return git("show", "%s:%s" % (base, path))
    except subprocess.CalledProcessError:
        return None


def known_tests():
    found = set()
    for d in TEST_DIRS:
        for f in Path(d).rglob("*"):
            if not f.is_file() or f.suffix not in (".rs", ".mjs", ".js", ".sh", ".py"):
                continue
            for letter, first, last in TEST_NAME.findall(f.read_text(encoding="utf-8", errors="replace")):
                letter = letter.upper()
                for n in range(int(first), int(last or first) + 1):
                    found.add("%s%02d" % (letter, n))
    return found


def check_ids(rep, base):
    guide = Path(GUIDE).read_text(encoding="utf-8")
    how = Path(HOW).read_text(encoding="utf-8")
    ids = FEATURE.findall(guide)
    seen = set()
    for i in ids:
        if i in seen:
            rep.error("%s is listed twice" % i, GUIDE)
        seen.add(i)

    rows = {}
    for i, cells in ROW.findall(how):
        if i in rows:
            rep.error("%s has two rows in the test table" % i, HOW)
        rows[i] = cells.split("|")[-1].strip()

    for i in sorted(seen - rows.keys()):
        rep.error("%s has no row in the test table" % i, HOW)
    for i in sorted(rows.keys() - seen):
        rep.error("%s is in the test table but not in the feature list" % i, HOW)

    tests = known_tests()
    for i, cell in sorted(rows.items()):
        for t in TEST_REF.findall(cell):
            t = t.upper()
            if t not in tests:
                rep.error("%s names test %s, which no longer exists" % (i, t), HOW)

    if base:
        old = at_base(base, GUIDE)
        if old is not None:
            for i in sorted(set(FEATURE.findall(old)) - seen):
                rep.error("%s was deleted. Keep the line and mark it *(retired)*" % i, GUIDE)

    mapped = sum(1 for c in rows.values() if TEST_REF.search(c))
    rep.ok("%d features, %d covered by a named test" % (len(seen), mapped))


def check_prose(rep, pages, detector, no_slop=None):
    if pages and not detector and no_slop:
        rep.warn("anti-slop score skipped: %s. Em dashes are still checked, and CI runs the score" % no_slop)
    for page in pages:
        text = Path(page).read_text(encoding="utf-8")
        dashes = text.count("—")
        if dashes:
            rep.error("%d em dash%s. Use a period, comma or colon" % (dashes, "" if dashes == 1 else "es"), page)
        if not detector and no_slop:
            continue
        if not detector:
            rep.error("no detector given, so the anti-slop check didn't run (see docs/VOICE.md)", page)
            continue
        out = subprocess.run(
            ["node", detector, "--file", page, "--context", "technical", "--source-mode", "rendered-markdown"],
            capture_output=True, text=True,
        )
        if out.returncode not in (0, 1) or not out.stdout.strip():
            rep.error("the detector failed: %s" % (out.stderr.strip() or "no output"), page)
            continue
        result = json.loads(out.stdout)
        issues = "; ".join(i.get("text", "") for i in result.get("issues", []))
        if result["score"] > MAX_SCORE:
            rep.error("detector score %s (at most %d): %s" % (result["score"], MAX_SCORE, issues), page)
        else:
            rep.ok("%s scores %s (%s)" % (page, result["score"], issues or "no flags"))


def check_code_without_docs(rep, changed, body):
    code = [f for f in changed if f.startswith(CODE)]
    if not code:
        rep.ok("no code changes")
        return
    if GUIDE in changed or HOW in changed:
        rep.ok("code and docs changed together")
        return
    if OPT_OUT.search(body or ""):
        rep.ok("code changed; the pull request or a commit says the docs need no update")
        return
    msg = ("%d code file%s changed but %s and %s didn't. Update them, or add a line "
           "\"Docs: not needed (reason)\" to the pull request or a commit message" % (len(code), "" if len(code) == 1 else "s", GUIDE, HOW))
    if os.environ.get("DOCS_STRICT") == "1":
        rep.error(msg)
    else:
        rep.warn(msg + " (warning only during the trial)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--base", default="origin/main", help="branch to compare with (default origin/main)")
    ap.add_argument("--all", action="store_true", help="check every page; skip the code-without-docs check")
    ap.add_argument("--detector", default=os.environ.get("AAW_DETECT"), help="path to avoid-ai-writing's detect.js")
    ap.add_argument("--no-slop", metavar="REASON", help="skip the detector score with this warning instead of failing")
    args = ap.parse_args()

    os.chdir(git("rev-parse", "--show-toplevel").strip())
    rep = Report()

    base = None if args.all else args.base
    if base:
        changed = git("diff", "--name-only", "%s...HEAD" % base).split()
        changed += git("diff", "--name-only", "HEAD").split()  # uncommitted, for local runs
        changed = sorted(set(changed))
    else:
        changed = []

    check_ids(rep, base)
    pages = PROSE if args.all else [p for p in PROSE if p in changed]
    check_prose(rep, [p for p in pages if Path(p).exists()], args.detector, args.no_slop)
    if base:
        check_code_without_docs(rep, changed, os.environ.get("PR_BODY", ""))

    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as f:
            f.write("## Docs checks\n\n" + "\n".join(rep.lines) + "\n")
    sys.exit(1 if rep.errors else 0)


if __name__ == "__main__":
    main()
