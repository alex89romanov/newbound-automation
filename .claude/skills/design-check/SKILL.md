---
name: design-check
description: Hold Automations UI changes to Newbound's design standard. Use whenever a change in this repo touches the page code under data/ (.css, .js, .html, .svg), before calling the work done or opening or updating a pull request.
---

# Check a UI change against the design standard

The standard is `docs/design/DESIGN.md` in mraiser/newbound (with `bench.md` Part V under it, and `icons.md` for icons): https://github.com/mraiser/newbound/blob/master/docs/design/DESIGN.md. Alex decides UI and UX.

## 1. Read the standard

Read DESIGN.md in full before you change any UI. For an icon, read icons.md too. Don't work from memory: the numbers change.

Automations doesn't follow the standard everywhere yet (its redesign is phase 3 of DESIGN.md §X.15, and `docs/design-audit.md` lists the gaps). New and changed lines follow it anyway. Don't restyle lines you didn't need to touch: keep the change small and leave the redesign to its own pull request.

Never hand-edit files under `data/`. Change controls through Newbound (the Dev app, or `tools/nb.py upsert`), then commit what it writes.

## 2. Run the check

```bash
python3 tools/check.py
```

It runs the docs check and, when it finds a Newbound checkout (`NEWBOUND_CORE`, or the one this repo sits in), Newbound's design check against `origin/main`, uncommitted work included. CI always runs the design check (`.github/workflows/design.yml`). Fix every design error it reports on your lines. Each message names the rule and the DESIGN.md section. If a line breaks a rule on purpose, add a comment `design-ok: <reason>` on that line and say why in the pull request. Don't use it to skip a fix.

## 3. Look at the screen

The script only judges values. Whether the screen is right is a person's call, so look at it:

1. Start a disposable instance with the change (README, **Tests**; `tools/nb.py make-instance`), or reuse one you have.
2. Open every screen the change touches and take a screenshot at 1440 px and at 390 px wide. `qa/6-qa/alignment/tools/run.py` does this for every Automations state (see `qa/6-qa/alignment/README.md`); for one screen, any browser you can drive is fine.
3. Look at each screenshot next to DESIGN.md and go through this list. Note each miss with its section.

- **Header (§X.2):** 52 px; ⌂ 16 px from the edge; title in the display face, 16/500; the last item of the path is white; right side from the edge in: the alerts bell (admins), a thin line, `?`, ⚙, Show details, search, page action; nothing in the centre; no ⋮.
- **Side list (§X.4):** 280 px, rows 40 px, the selected row `--panel-2` with a 2 px amber bar on its left.
- **Content (§X.5):** the width for the kind of page (860, 1056 or full with 24 px edges); one page heading, 20/500, with one 13 px line under it.
- **Buttons (§X.10):** 32 px tall, 13/500; at most one main button per screen or dialog, on the right; a danger button never next to it, with an inline type-the-name confirm.
- **Focus (§X.10, §X.11):** Tab through the change. Buttons, tabs and rows show their hover look; text fields show the amber ring.
- **Words (§X.9):** sentence case; UPPERCASE only for 11 px mono section labels; a label says what happens ("Delete automation", not "OK").
- **Colour (§X.7):** amber only for interaction; `--text-faint` never on text someone has to read; red text uses `--danger-text`.
- **Dialogs (§X.12):** a popover for up to about 4 fields, a 420 px drawer for more; a title, ✕ at the top right, Escape closes.
- **Phones (§X.2, §X.4):** under 760 px the list is the first page and the path is the way back; nothing scrolls sideways.
- **Type (§X.8):** names of platform things in mono, explanations in sans.

Fix what you can. If a miss needs a decision (the standard and the screen disagree, or the standard doesn't say), ask Alex instead of guessing.

## 4. In the pull request

Add a **Design** section: the screens you looked at (attach the screenshots), what the check reported, any `design-ok` line and why, and anything left for Alex to decide.

CI runs the docs check (`.github/workflows/docs.yml`) and the design check (`.github/workflows/design.yml`), and so does the pre-push hook (`git config core.hooksPath .githooks`).
