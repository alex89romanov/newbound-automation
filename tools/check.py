#!/usr/bin/env python3
"""Every check a change must pass, in one command: the docs check
(tools/docs_check.py, rules in docs/VOICE.md) and Newbound's design check.
That one lives in mraiser/newbound (tools/design_check.py, rules in
docs/design/DESIGN.md) and runs from a Newbound checkout: NEWBOUND_CORE, or the
one this repo sits in. Without one it is skipped here; CI always runs it
(.github/workflows/design.yml). CI and the pre-push hook both run this file.

    python3 tools/check.py                  changes since origin/main, uncommitted work included
    python3 tools/check.py --base <ref>     changes since another branch or commit
    python3 tools/check.py --all            every docs page, and the full design audit

The anti-slop score needs node and the pinned avoid-ai-writing detector. It is
looked for in this order: --detector, $AAW_DETECT, then a clone in the git
folder (shared by every worktree). Make that clone once:

    python3 tools/check.py --install-detector

That needs the network once; the checks never do. Outside CI, if node or the
pinned clone is missing, only the score is skipped, with a warning. In CI it
fails instead.

DOCS_STRICT comes from the environment, or else from
.github/workflows/docs.yml, so the hook and CI follow the same setting.

Standard library only; runs on Linux, macOS, Windows and the Pi.
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

# The avoid-ai-writing commit we reviewed. Move it together with AAW_REF in
# .github/workflows/docs.yml and the commit named in docs/VOICE.md.
AAW_REF = "2da78ab971c3e2bb0080d38d9245e9cd7460e9ab"
AAW_URL = "https://github.com/conorbronsdon/avoid-ai-writing"
DETECT = "skills/avoid-ai-writing/scripts/detect.js"
WORKFLOW = ".github/workflows/docs.yml"

IN_CI = os.environ.get("GITHUB_ACTIONS") == "true"


def git(*args, cwd=None):
    r = subprocess.run(["git", *args], capture_output=True, text=True, cwd=cwd)
    return r.stdout.strip() if r.returncode == 0 else None


def clone_dir():
    # Relative to the top of the checkout (main() chdirs there first); a
    # linked worktree gets an absolute path. Works on git older than 2.31.
    return Path(git("rev-parse", "--git-common-dir") or ".git").resolve() / "aaw"


def find_detector(given):
    """Returns (path to detect.js or None, why it's missing)."""
    if given:
        return (given, None) if Path(given).is_file() else (None, "no detector at %s" % given)
    d = clone_dir()
    if not (d / DETECT).is_file():
        return None, "the pinned detector isn't installed (python3 tools/check.py --install-detector)"
    head = git("rev-parse", "HEAD", cwd=str(d))
    if head != AAW_REF:
        return None, ("the detector clone in %s is at %s, not the reviewed commit %s "
                      "(python3 tools/check.py --install-detector)" % (d, (head or "?")[:12], AAW_REF[:12]))
    return str(d / DETECT), None


def install_detector():
    d = clone_dir()
    if not (d / ".git").exists():
        subprocess.run(["git", "clone", "-q", AAW_URL, str(d)], check=True)
    subprocess.run(["git", "-C", str(d), "fetch", "-q", "origin", AAW_REF], check=False)
    subprocess.run(["git", "-C", str(d), "checkout", "-q", "--detach", AAW_REF], check=True)
    print("detector ready at %s (commit %s)" % (d / DETECT, AAW_REF[:12]))


def strict_default():
    try:
        m = re.search(r'^\s*DOCS_STRICT:\s*"?(\d)"?', Path(WORKFLOW).read_text(encoding="utf-8"), re.M)
        return m.group(1) if m else "0"
    except OSError:
        return "0"


def newbound_core():
    """A Newbound checkout that has the design check: NEWBOUND_CORE, or the one this
    repo sits in (newbound/repositories/<app>), or a sibling folder named newbound."""
    cands = [os.environ.get("NEWBOUND_CORE")]
    common = git("rev-parse", "--path-format=absolute", "--git-common-dir")
    if common:
        main_checkout = Path(common).parent
        cands += [main_checkout.parent.parent, main_checkout.parent / "newbound"]
    for c in cands:
        if c and (Path(c) / "tools" / "design_check.py").is_file():
            return Path(c).resolve()
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--base", default="origin/main", help="branch or commit to compare with (default origin/main)")
    ap.add_argument("--all", action="store_true", help="check every docs page and audit all UI code")
    ap.add_argument("--detector", default=os.environ.get("AAW_DETECT"), help="path to avoid-ai-writing's detect.js")
    ap.add_argument("--install-detector", action="store_true", help="clone the pinned detector into the git folder")
    args = ap.parse_args()

    top = git("rev-parse", "--show-toplevel")
    if not top:
        sys.exit("check.py: not inside a git checkout")
    os.chdir(top)
    if args.install_detector:
        install_detector()
        return

    env = dict(os.environ)
    env.setdefault("DOCS_STRICT", strict_default())
    failed = False

    docs = [sys.executable, "tools/docs_check.py"] + (["--all"] if args.all else ["--base", args.base])
    if IN_CI and os.environ.get("AAW_REF") and os.environ["AAW_REF"] != AAW_REF:
        print("::error::AAW_REF in %s (%s) and in tools/check.py (%s) differ. Move both together"
              % (WORKFLOW, os.environ["AAW_REF"][:12], AAW_REF[:12]))
        failed = True
    detector, why = find_detector(args.detector)
    if detector and not shutil.which("node"):
        detector, why = None, "node isn't installed"
    if detector:
        docs += ["--detector", detector]
    elif not IN_CI:
        docs += ["--no-slop", why]
    # In CI a missing detector stays an error inside docs_check.

    print("== docs (docs/VOICE.md)", flush=True)
    failed |= subprocess.run(docs, env=env).returncode != 0
    print("== design (docs/design/DESIGN.md in mraiser/newbound)", flush=True)
    core = newbound_core()
    if core:
        design = [sys.executable, str(core / "tools" / "design_check.py"), "--root", top] + \
                 (["--all"] if args.all else ["--base", args.base])
        failed |= subprocess.run(design, env=env, cwd=core).returncode != 0
    else:
        print("design: skipped here, no Newbound checkout with tools/design_check.py found "
              "(set NEWBOUND_CORE to one). CI runs it (.github/workflows/design.yml).")

    print("FAILED: fix the errors above." if failed else "All checks passed.")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
