#!/usr/bin/env python3
"""Design check for Newbound UI code. The rules are in docs/DESIGN.md.

Reads the numbers from the pinned copies of the design standard
(docs/DESIGN.md, docs/bench.md, docs/icons.md) and checks the UI files under
data/ (.css, .js, .html, .svg). Only rules a script can judge for certain are
here. Whether a screen looks right stays with people.

Ratchet: by default only lines added or changed against --base must comply.
Older lines are counted and summed up, never failed, so a change that touches
one line of an old file doesn't have to fix the whole file.

    python3 tools/design_check.py                     changed lines vs origin/main
    python3 tools/design_check.py --base origin/main --committed   ignore uncommitted work
    python3 tools/design_check.py --all               full audit, never fails
    python3 tools/design_check.py --all --markdown docs/design-audit.md

A line that breaks a rule on purpose carries a comment `design-ok: <reason>`.

Rules (D = error on a changed line, W = warning only):
  D01 colour literal         colours come only from app.tokens (X.7, X.15)
  D02 unknown token          var(--x) must name an app.tokens token (X.7)
  D03 font family            fonts come from --sans, --mono or --disp (X.8)
  D04 font size              only the size scale (X.8)
  D05 spacing                margin, padding and gap use the spacing scale (X.14)
  D06 corner radius          8 or 10 px, fully round, or 25% for app tiles (X.14)
  D07 shadow                 only the three shadows in X.14
  D08 native picker          no native date or colour picker (X.11, bench 5.4)
  D09 hexagon                no ⬡ anywhere (DESIGN.md, bench 3.2 change)
  D10 icon effects           icons are flat: no gradient, filter, shadow,
                             non-scaling stroke (icons.md)
  D11 icon grid              icon viewBox and stroke width (icons.md)
  D12 tile plate             app tile plates are see-through (icons.md v1.1)
  D13 icon size              an SVG file has no fixed width or height (icons.md)
  W01 font weight            X.8 lists only 400 and 500

Needs git. Standard library only.
"""
import argparse
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

DESIGN = "docs/DESIGN.md"
BENCH = "docs/bench.md"
ICONS = "docs/icons.md"
UI_ROOT = "data/"
UI_EXT = (".css", ".js", ".html", ".svg")

IN_CI = os.environ.get("GITHUB_ACTIONS") == "true"

# Names app.tokens (contract v1) already ships for things the standard
# describes in words but never names: the display face and the facet hues.
CONTRACT_NAMES = {"--disp": None, "--f-html": "html", "--f-css": "css", "--f-js": "js",
                  "--f-data": "data", "--f-3d": "3d", "--f-cmd": "commands"}

RULES = {
    "D01": "colour literal", "D02": "unknown token", "D03": "font family",
    "D04": "font size", "D05": "spacing", "D06": "corner radius", "D07": "shadow",
    "D08": "native picker", "D09": "hexagon", "D10": "icon effects",
    "D11": "icon grid", "D12": "tile plate", "D13": "icon size", "W01": "font weight",
}

NAMED_COLOURS = ("black white red green blue yellow orange purple gray grey silver maroon "
                 "navy teal olive lime aqua fuchsia pink brown gold cyan magenta indigo violet "
                 "beige coral crimson khaki salmon tomato turquoise").split()
COLOUR_PROPS = re.compile(r"^(color|background(-color)?|border(-(top|right|bottom|left))?(-color)?|"
                          r"outline(-color)?|fill|stroke|box-shadow|text-shadow|caret-color|"
                          r"accent-color|text-decoration(-color)?|column-rule(-color)?)$")
HEX = re.compile(r"(?<![&\w])#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})(?![\w-])")
FUNC = re.compile(r"\b(rgba?|hsla?|hwb|lab|lch|oklab|oklch)\(\s*[^)]*\)", re.I)
PX = re.compile(r"(?<![\w.#-])(-?\d*\.?\d+)px\b")
WAIVER = re.compile(r"design-ok:\s*\S")
# CSS-like declarations inside JS or HTML strings: only properties we judge.
JS_DECL = re.compile(r"(?<![\w-])(color|background(?:-color)?|border(?:-(?:top|right|bottom|left))?(?:-color)?|"
                     r"outline(?:-color)?|fill|stroke|box-shadow|text-shadow|caret-color|accent-color|"
                     r"font(?:-family|-size|-weight)?|margin(?:-[a-z-]+)?|padding(?:-[a-z-]+)?|gap|row-gap|"
                     r"column-gap|border(?:-[a-z]+)*-radius)\s*:\s*([^;'\"`}<>]*)")
CSS_DECL = re.compile(r"(?<![\w-])(-{0,2}[a-zA-Z][\w-]*)\s*:\s*([^;{}]*)")
JS_STYLE = re.compile(r"\.style\.(fontSize|fontFamily|fontWeight|margin\w*|padding\w*|gap|rowGap|columnGap|"
                      r"borderRadius|\w*[Rr]adius|boxShadow|color|background\w*|border\w*Color|fill|stroke)"
                      r"\s*=\s*['\"`]([^'\"`]*)['\"`]")
ATTR_COLOUR = re.compile(r"=\s*\\?['\"`]\s*(#[0-9a-fA-F]{3,8}|(?:rgba?|hsla?)\([^)]*\))")
PICKER = re.compile(r"type\s*=\s*\\?['\"]?(date|datetime-local|month|week|color)\b", re.I)
HEXAGON = re.compile(r"⬡|&#x2b21;|&#11041;|\\u2b21", re.I)
ICON_FX = re.compile(r"<(linearGradient|radialGradient|filter)\b|\bfilter\s*=|drop-shadow|"
                     r"non-scaling-stroke", re.I)
SVG_TAG = re.compile(r"<svg\b[^>]*>", re.I)
G_TAG = re.compile(r"<g\b[^>]*>", re.I)


def camel_to_css(name):
    return re.sub(r"[A-Z]", lambda m: "-" + m.group(0).lower(), name)


def norm(v):
    return re.sub(r"(?<![\d.])0\.", ".", re.sub(r"\s+", "", v).lower())


class Standard:
    """The numbers, read from the pinned docs. Fails loudly if a doc changed shape."""

    def __init__(self, root):
        d = (root / DESIGN).read_text(encoding="utf-8")
        b = (root / BENCH).read_text(encoding="utf-8")
        i = (root / ICONS).read_text(encoding="utf-8")
        m = re.search(r"at commit `([0-9a-f]{40})`", d)
        self.pin = m.group(1) if m else "unknown"

        self.sizes = self._nums(d, r"\*\*Size scale:\*\*\s*([\d, ]+(?:and )?\d*) px", "the size scale (X.8)")
        self.spacing = self._nums(d, r"\*\*Spacing:\*\*[^.]*?one of ([\d, ]+(?:and )?\d*) px", "the spacing scale (X.14)")
        m = re.search(r"\*\*Corners:\*\*\s*(\d+) px for controls[^.]*?, (\d+) px for cards", d)
        if not m:
            self._shape("the corner radii (X.14)")
        self.radii = {int(m.group(1)), int(m.group(2))}
        self.tile_radius = "25%" if "App tiles keep 25%" in d else None
        # v1.1: avatar initials are sized to their circle (`font-size: 40cqh`), the one text off the scale.
        m = re.search(r"`font-size: (\d+cqh)`", d)
        self.initials = m.group(1) if m else None
        m = re.search(r"\*\*Depth:\*\*(.*)", d)
        self.shadows = [norm(s) for s in re.findall(r"`([^`]*rgba\([^`]*)`", m.group(1))] if m else []
        if len(self.shadows) < 3:
            self._shape("the three shadows (X.14)")

        # Token names and values: bench §5.2 table and facet line, DESIGN.md X.7.
        self.tokens = {}
        for name, val in re.findall(r"^\| `(--[\w-]+)` \| `([^`]+)` \|", b, re.M):
            self.tokens[name] = val
        facets = dict(re.findall(r"(\w+) `(#[0-9A-Fa-f]{6})`", b[b.find("Facet hues"):b.find("All neutrals")]))
        for name, key in CONTRACT_NAMES.items():
            self.tokens[name] = facets.get(key) if key else None
        for key in ("good", "danger"):
            self.tokens["--" + key] = facets.get(key)
        for name in re.findall(r"`(--[\w-]+)", d):
            self.tokens.setdefault(name, None)
        for name, val in re.findall(r"`(--[\w-]+):\s*([^`]+)`", d):
            self.tokens[name] = val.strip()
        if "--ground" not in self.tokens or "--danger-text" not in self.tokens:
            self._shape("the token names (bench 5.2, X.7)")

        # Icons: palette from the front matter, grid from the coordinate table.
        fm = i.split("\n---", 1)[0]
        self.icon_colours = {c.lower() for c in re.findall(r'"(#[0-9a-fA-F]{6})"', fm)}
        self.grid = {}
        for vb, stroke in re.findall(r"^\|[^|]+\| `(0 0 \d+ \d+)` \|[^|]*\| ([\d.]+) ", i, re.M):
            self.grid[vb] = float(stroke)
        if len(self.grid) < 3 or not self.icon_colours:
            self._shape("the icon grid or palette (icons.md)")
        self.plate_see_through = 'fill="none"' in i and "see-through" in i

    @staticmethod
    def _nums(text, pattern, what):
        m = re.search(pattern, text)
        if not m:
            Standard._shape(what)
        return {int(n) for n in re.findall(r"\d+", m.group(1))}

    @staticmethod
    def _shape(what):
        sys.exit("design_check: couldn't read %s from the pinned docs. "
                 "Did a new copy change its wording? Update tools/design_check.py." % what)


class Issue:
    __slots__ = ("path", "line", "rule", "msg", "value")

    def __init__(self, path, line, rule, msg, value=""):
        self.path, self.line, self.rule, self.msg, self.value = path, line, rule, msg, value


def split_var(s, start):
    """s[start:] begins with 'var('. Returns (name, fallback or None, end index)."""
    depth, i = 0, start + 3
    comma = None
    while i < len(s):
        c = s[i]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                break
        elif c == "," and depth == 1 and comma is None:
            comma = i
        i += 1
    inner_end = i
    name = s[start + 4:comma if comma else inner_end].strip()
    fb = s[comma + 1:inner_end].strip() if comma else None
    return name, fb, inner_end + 1


class Scanner:
    def __init__(self, std, declared=()):
        self.std = std
        # Custom properties any UI file sets (CSS, or JS like style="--h:120"):
        # local layout values, not colours from outside app.tokens.
        self.declared = set(declared)

    # ---------------------------------------------------------- text prep
    @staticmethod
    def css_lines(text):
        """Per line, only the characters that sit inside a declaration block."""
        out, buf, stack, sel = [], [], [], []
        in_comment = False
        i = 0
        while i < len(text):
            c = text[i]
            if in_comment:
                if text.startswith("*/", i):
                    in_comment = False
                    buf.append("  ")
                    i += 2
                    continue
                buf.append("\n" if c == "\n" else " ")
            elif text.startswith("/*", i):
                in_comment = True
                buf.append("  ")
                i += 2
                continue
            elif c == "{":
                head = "".join(sel).strip()
                stack.append("rules" if re.match(r"@(media|supports|container|layer|document)\b", head) else "decl")
                sel = []
                buf.append(" ")
            elif c == "}":
                if stack:
                    stack.pop()
                sel = []
                buf.append(";")
            elif c == "\n":
                buf.append("\n")
                if not (stack and stack[-1] == "decl"):
                    sel.append(" ")
            elif stack and stack[-1] == "decl":
                buf.append(c)
            else:
                sel.append(c)
                if c == ";":
                    sel = []
                buf.append(" ")
            i += 1
        out = "".join(buf).split("\n")
        return out

    @staticmethod
    def strip_block_comments(text, open_, close):
        out, i, depth = [], 0, False
        while i < len(text):
            if not depth and text.startswith(open_, i):
                depth = True
                out.append(" " * len(open_))
                i += len(open_)
                continue
            if depth and text.startswith(close, i):
                depth = False
                out.append(" " * len(close))
                i += len(close)
                continue
            c = text[i]
            out.append(c if (not depth or c == "\n") else " ")
            i += 1
        return "".join(out).split("\n")

    # ---------------------------------------------------------- one file
    def scan(self, path, text):
        ext = Path(path).suffix
        raw = text.split("\n")
        declared = self.declared | set(re.findall(r"(--[\w-]+)\s*:", text))
        if ext == ".css":
            lines = self.css_lines(text)
        elif ext == ".js":
            lines = [l if not l.lstrip().startswith("//") else "" for l in self.strip_block_comments(text, "/*", "*/")]
        else:
            lines = self.strip_block_comments(text, "<!--", "-->")
        issues = []
        waived = 0
        for n, line in enumerate(lines, 1):
            if n <= len(raw) and WAIVER.search(raw[n - 1]):
                waived += 1
                continue
            found = []
            self.scan_line(ext, line, raw[n - 1] if n <= len(raw) else "", declared, found)
            for rule, msg, value in found:
                issues.append(Issue(path, n, rule, msg, value))
        if ext == ".svg":
            self.scan_svg_file(path, text, issues)
        return issues, waived

    def scan_line(self, ext, line, raw, declared, out):
        if not line.strip():
            return
        if ext == ".css":
            decls = [(p.lower(), v) for p, v in CSS_DECL.findall(line)]
        elif ext == ".svg":
            decls = []
        else:
            decls = [(p.lower(), v) for p, v in JS_DECL.findall(line)]
            decls += [(camel_to_css(p), v) for p, v in JS_STYLE.findall(line)]
        colour_spans = []
        for prop, value in decls:
            self.check_decl(prop, value, declared, out, colour_spans)

        if ext != ".css":
            # Colours outside declarations: SVG attributes, canvas styles, rgb() anywhere.
            for m in ATTR_COLOUR.finditer(line):
                v = m.group(1)
                if ext == ".svg":
                    if v.lower() not in self.std.icon_colours:
                        out.append(("D01", "colour %s isn't in the icons.md palette" % v, v))
                elif not any(v in s for s in colour_spans):
                    out.append(("D01", "colour %s: use currentColor or a token (X.7)" % v, v))
            if ext != ".svg":
                for m in FUNC.finditer(line):
                    v = m.group(0)
                    if not any(v in s for s in colour_spans) and not ATTR_COLOUR.search(line[max(0, m.start() - 3):m.end()]):
                        out.append(("D01", "colour %s: use a token from app.tokens (X.7)" % v, v))

        for m in re.finditer(r"var\(\s*(--[\w-]+)", line):
            if m.group(1) not in self.std.tokens and m.group(1) not in declared:
                out.append(("D02", "%s isn't an app.tokens token (X.7)" % m.group(1), m.group(1)))
        if PICKER.search(line):
            out.append(("D08", "native %s picker: use a Newbound control (X.11)" % PICKER.search(line).group(1).lower(), ""))
        if HEXAGON.search(raw):
            out.append(("D09", "the ⬡ glyph is gone everywhere (DESIGN.md, bench 3.2)", "⬡"))
        if ICON_FX.search(line) and ("<svg" in line or ext == ".svg" or "<path" in line):
            out.append(("D10", "icons are flat: no gradient, filter, shadow or non-scaling stroke (icons.md)", ICON_FX.search(line).group(0)))
        if ext != ".svg":
            for tag in SVG_TAG.findall(line):
                self.check_svg_tag(tag, None, out)

    # ---------------------------------------------------------- declarations
    def resolve_vars(self, value, out, spans):
        """Removes var(...) groups. A literal fallback must equal the token's value."""
        s, res, i = value, [], 0
        while True:
            j = s.find("var(", i)
            if j < 0:
                res.append(s[i:])
                break
            res.append(s[i:j])
            name, fb, end = split_var(s, j)
            if fb:
                inner = self.resolve_vars(fb, out, spans) if "var(" in fb else fb
                known = self.std.tokens.get(name)
                lit = [m.group(0) for m in HEX.finditer(inner)] + [m.group(0) for m in FUNC.finditer(inner)]
                for v in lit:
                    if known and norm(v) == norm(known):
                        spans.append(v)
                    elif known is None and name in self.std.tokens:
                        spans.append(v)  # the standard names it but gives no value to compare
                    else:
                        spans.append(v)
                        out.append(("D01", "fallback %s for %s isn't the token's value %s (X.7)" % (v, name, known or "?"), v))
            res.append(" ")
            i = end
        return "".join(res)

    def check_decl(self, prop, value, declared, out, spans):
        value = value.replace("!important", "").strip()
        if not value:
            return
        bare = self.resolve_vars(value, out, spans)

        if prop == "box-shadow" or "drop-shadow" in bare:
            if norm(value) in self.std.shadows or norm(bare) in self.std.shadows:
                spans.extend(m.group(0) for m in FUNC.finditer(value))
            else:
                for m in list(HEX.finditer(bare)) + list(FUNC.finditer(bare)):
                    spans.append(m.group(0))
                    out.append(("D07", "shadow `%s` isn't one of the three in X.14" % value.strip(), value.strip()))
                    break
        for m in list(HEX.finditer(bare)) + list(FUNC.finditer(bare)):
            if m.group(0) in spans:
                continue
            spans.append(m.group(0))
            shown = m.group(0)
            if "  " in shown:  # a var() was inside: show what the code says
                f = re.search(re.escape(shown.split("(")[0]) + r"\([^;]*?\)\s*(?=[,;]|$)", value)
                shown = f.group(0).strip() if f else shown
            what = "declares its own colour" if prop.startswith("--") else "use a token from app.tokens"
            out.append(("D01", "colour %s in %s: %s (X.7)" % (shown, prop, what), shown))
        if COLOUR_PROPS.match(prop):
            for w in re.findall(r"[a-zA-Z]+", bare):
                if w.lower() in NAMED_COLOURS:
                    out.append(("D01", "colour `%s` in %s: use a token from app.tokens (X.7)" % (w, prop), w.lower()))

        if prop == "font-family":
            left = re.sub(r"\b(inherit|initial|unset)\b|,", " ", bare).strip()
            if left:
                out.append(("D03", "font-family `%s`: use var(--sans), var(--mono) or var(--disp) (X.8)" % value, value))
        elif prop == "font":
            if not re.fullmatch(r"\s*(inherit|initial|unset)\s*", bare):
                rest = bare
                m = re.search(r"(?<![\w.])(\d*\.?\d+)(px|em|rem|%|pt)(?:\s*/\s*[\d.]+\w*%?)?", rest)
                if m:
                    self.check_size(m.group(0).split("/")[0].strip(), out)
                    rest = rest[:m.start()] + rest[m.end():]
                    self.check_weight(rest[:m.start()], out)
                rest = re.sub(r"\b(normal|italic|oblique|bold|bolder|lighter|small-caps|\d{3})\b|,", " ", rest).strip()
                if rest:
                    out.append(("D03", "font family `%s`: use var(--sans), var(--mono) or var(--disp) (X.8)" % rest, rest))
        elif prop == "font-size":
            if "var(" not in value:
                self.check_size(bare.strip(), out)
        elif prop == "font-weight":
            self.check_weight(bare, out)
        elif re.match(r"^(margin|padding)(-[a-z-]+)?$|^(row-|column-)?gap$", prop):
            for v in PX.findall(bare):
                n = abs(float(v))
                if n and n not in self.std.spacing:
                    out.append(("D05", "%s %spx: spacing is one of %s px (X.14)" % (prop, v, self.scale(self.std.spacing)), "%spx" % v))
        elif re.match(r"^border(-[a-z]+)*-radius$", prop):
            for tok in re.split(r"[\s/]+", bare.strip()):
                if not tok or tok in ("0", "inherit", "initial", "unset"):
                    continue
                m = re.fullmatch(r"(\d*\.?\d+)(px|%)", tok)
                ok = False
                if m:
                    n, unit = float(m.group(1)), m.group(2)
                    ok = (unit == "px" and (n == 0 or n in self.std.radii or n >= 999)) or \
                         (unit == "%" and (n >= 50 or (self.std.tile_radius and tok == self.std.tile_radius)))
                if not ok:
                    out.append(("D06", "radius %s: corners are %s px, fully round, or 25%% for app tiles (X.14)"
                                % (tok, " or ".join(str(r) for r in sorted(self.std.radii))), tok))

    def check_size(self, v, out):
        if re.fullmatch(r"inherit|initial|unset|", v):
            return
        if self.std.initials and v == self.std.initials:
            return
        m = re.fullmatch(r"(\d*\.?\d+)px", v)
        if not m or float(m.group(1)) not in self.std.sizes:
            out.append(("D04", "font size %s: the scale is %s px (X.8)" % (v, self.scale(self.std.sizes)), v))

    def check_weight(self, v, out):
        for w in re.findall(r"\b([1-9]00|bold|bolder)\b", v):
            if w not in ("400", "500"):
                out.append(("W01", "font weight %s: X.8 lists 400 and 500" % w, w))

    @staticmethod
    def scale(s):
        return ", ".join(str(n) for n in sorted(s))

    # ---------------------------------------------------------- icons
    def check_svg_tag(self, tag, group, out):
        m = re.search(r'viewBox\s*=\s*\\?["\']([^"\'\\]+)', tag)
        if not m:
            return
        vb = " ".join(m.group(1).split())
        if vb not in self.std.grid:
            out.append(("D11", "icon viewBox \"%s\": use %s (icons.md)" % (vb, ", ".join('"%s"' % g for g in self.std.grid)), vb))
            return
        sw = re.search(r'stroke-width\s*=\s*\\?["\']([\d.]+)', tag)
        scale = 1.0
        if not sw and group:
            sw = re.search(r'stroke-width\s*=\s*["\']([\d.]+)', group)
            sc = re.search(r"scale\(\s*([\d.]+)", group)
            scale = float(sc.group(1)) if sc else 1.0
        if sw:
            eff = float(sw.group(1)) * scale
            want = self.std.grid[vb]
            if abs(eff - want) > 0.01:
                out.append(("D11", "stroke %.2f on a %s grid: icons.md says %s" % (eff, vb.split()[-1], want), "%.2f" % eff))

    def scan_svg_file(self, path, text, issues):
        def line_of(i):
            return text.count("\n", 0, i) + 1
        m = SVG_TAG.search(text)
        if not m:
            return
        tag = m.group(0)
        if re.search(r"\s(width|height)\s*=", tag):
            issues.append(Issue(path, line_of(m.start()), "D13", "an SVG file sets no width or height; the page sizes it (icons.md)"))
        g = G_TAG.search(text, m.end())
        found = []
        self.check_svg_tag(tag, g.group(0) if g else None, found)
        for rule, msg, value in found:
            issues.append(Issue(path, line_of(m.start()), rule, msg, value))
        for r in re.finditer(r"<rect\b[^>]*>", text):
            t = r.group(0)
            if re.search(r'width="63"', t) and re.search(r'height="63"', t) and self.std.plate_see_through:
                fill = re.search(r'fill="([^"]*)"', t)
                if not fill or fill.group(1) != "none":
                    issues.append(Issue(path, line_of(r.start()), "D12",
                                        "app tile plate has a fill: tiles are see-through, fill=\"none\" (icons.md v1.1)",
                                        fill.group(1) if fill else ""))


# -------------------------------------------------------------- git
def git(*args):
    r = subprocess.run(["git", *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode:
        raise RuntimeError("git %s: %s" % (" ".join(args), r.stderr.strip()))
    return r.stdout


def ui_file(p):
    return p.startswith(UI_ROOT) and p.endswith(UI_EXT)


def all_files(committed):
    files = git("ls-files", "-z", "--", UI_ROOT).split("\0")
    if not committed:
        files += git("ls-files", "-z", "-o", "--exclude-standard", "--", UI_ROOT).split("\0")
    return sorted({f for f in files if f and ui_file(f)})


def read(path, committed):
    if committed:
        try:
            return git("show", "HEAD:" + path)
        except RuntimeError:
            return None
    p = Path(path)
    return p.read_text(encoding="utf-8", errors="replace") if p.exists() else None


def changed_lines(base, committed):
    """{path: set of new line numbers} for lines added or changed since base."""
    mb = git("merge-base", base, "HEAD").strip()
    args = ["diff", "-U0", "--no-color", "--no-ext-diff", mb] + (["HEAD"] if committed else []) + ["--", UI_ROOT]
    out = defaultdict(set)
    path = None
    for line in git(*args).splitlines():
        if line.startswith("+++ "):
            p = line[4:]
            path = p[2:] if p.startswith("b/") else None
        elif line.startswith("@@") and path and ui_file(path):
            m = re.search(r"\+(\d+)(?:,(\d+))?", line)
            start, count = int(m.group(1)), int(m.group(2) if m.group(2) is not None else 1)
            out[path].update(range(start, start + count))
    if not committed:
        for f in git("ls-files", "-z", "-o", "--exclude-standard", "--", UI_ROOT).split("\0"):
            if f and ui_file(f):
                out[f].update(range(1, Path(f).read_text(encoding="utf-8", errors="replace").count("\n") + 2))
    return out


# -------------------------------------------------------------- output
def control_name(path):
    """data/automations/ab/cd/ef/gh/<id>.css -> the control's name from its meta file."""
    p = Path(path)
    meta = p.with_suffix("")
    if meta.exists() and meta.is_file():
        try:
            name = json.loads(meta.read_text(encoding="utf-8", errors="replace"))["data"]["name"]
            return "`%s` %s" % (name, p.suffix.lstrip("."))
        except (ValueError, KeyError, TypeError):
            pass
    if "/_APPS/" in path:
        return "app shell " + p.name
    return p.name


def say(level, issue):
    msg = "%s %s" % (issue.rule, issue.msg)
    if IN_CI:
        print("::%s file=%s,line=%d::%s" % (level, issue.path, issue.line, msg))
    else:
        print("%s: %s:%d: %s" % (level, issue.path, issue.line, msg))


def markdown(std, issues, waived, files, head):
    errs = [i for i in issues if i.rule.startswith("D")]
    warns = [i for i in issues if i.rule.startswith("W")]
    by_rule = Counter(i.rule for i in issues)
    files_by_rule = defaultdict(set)
    for i in issues:
        files_by_rule[i.rule].add(i.path)
    apps = sorted({"/".join(f.split("/")[:2]) for f in files})
    L = ["# Design audit: %s" % ", ".join("`%s`" % a for a in apps), "",
         "Generated by `python3 tools/design_check.py --all --markdown docs/design-audit.md` at commit `%s`, "
         "against the design standard pinned at `%s` ([docs/DESIGN.md](DESIGN.md)). "
         "Run it again to refresh; don't edit by hand." % (head[:12], std.pin[:12]), "",
         "This is the whole UI as it is today. It never fails a build: the check only fails lines a change adds or edits.", "",
         "## Size", "",
         "- **%d issues** (%d errors, %d warnings) in %d of %d UI files." % (len(issues), len(errs), len(warns),
                                                                          len({i.path for i in issues}), len(files)),
         "- %d line%s marked `design-ok`." % (waived, "" if waived == 1 else "s"), "",
         "| Rule | What | Issues | Files |", "|---|---|---|---|"]
    for r in sorted(RULES):
        if by_rule[r]:
            L.append("| %s | %s | %d | %d |" % (r, RULES[r], by_rule[r], len(files_by_rule[r])))
    L += ["", "## By file", "", "| File | Control | Errors | Warnings |", "|---|---|---|---|"]
    per = defaultdict(lambda: [0, 0])
    for i in issues:
        per[i.path][0 if i.rule.startswith("D") else 1] += 1
    for f in sorted(per, key=lambda f: -sum(per[f])):
        L.append("| `%s` | %s | %d | %d |" % (f, control_name(f), per[f][0], per[f][1]))
    L += ["", "## Values off the scale", "",
          "What a redesign has to map. Count of uses, most common first.", ""]
    for r, title in (("D05", "Spacing (scale: %s px)" % Scanner.scale(std.spacing)),
                     ("D04", "Font size (scale: %s px)" % Scanner.scale(std.sizes)),
                     ("D06", "Corner radius (8 or 10 px, round, 25%)"),
                     ("D01", "Colour literals"), ("W01", "Font weight")):
        c = Counter(i.value for i in issues if i.rule == r and i.value)
        if c:
            L.append("- **%s:** %s" % (title, ", ".join("`%s` ×%d" % (v, n) for v, n in c.most_common())))
    L += ["", "## Every issue", ""]
    for f in sorted(per):
        L += ["<details><summary><code>%s</code> (%s): %d</summary>" % (f, control_name(f), sum(per[f])), "",
              "| Line | Rule | Issue |", "|---|---|---|"]
        for i in sorted((i for i in issues if i.path == f), key=lambda i: (i.line, i.rule)):
            L.append("| %d | %s | %s |" % (i.line, i.rule, i.msg.replace("|", "\\|")))
        L += ["", "</details>", ""]
    return "\n".join(L).replace("\u2014", "-") + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--base", default="origin/main", help="branch to compare with (default origin/main)")
    ap.add_argument("--all", action="store_true", help="audit every UI file; never fails")
    ap.add_argument("--committed", action="store_true", help="check HEAD only: ignore uncommitted and untracked files")
    ap.add_argument("--markdown", help="with --all: write the audit as Markdown to this file")
    args = ap.parse_args()

    root = Path(git("rev-parse", "--show-toplevel").strip())
    os.chdir(root)
    std = Standard(root)
    files = all_files(args.committed)
    texts = {f: read(f, args.committed) for f in files}
    declared = set()
    for text in texts.values():
        declared |= set(re.findall(r"(--[\w-]+)\s*:", text or ""))
        declared |= set(re.findall(r"setProperty\(\s*['\"](--[\w-]+)", text or ""))
    scanner = Scanner(std, declared - set(std.tokens))

    results, waived = [], 0
    for f in files:
        text = texts[f]
        if text is None:
            continue
        found, w = scanner.scan(f, text)
        results += found
        waived += w

    lines = []
    if args.all:
        errs = sum(1 for i in results if i.rule.startswith("D"))
        print("design: %d issues (%d errors, %d warnings) in %d of %d UI files, standard %s"
              % (len(results), errs, len(results) - errs, len({i.path for i in results}), len(files), std.pin[:12]))
        for r, n in sorted(Counter(i.rule for i in results).items()):
            print("  %s %-15s %d" % (r, RULES[r], n))
        if args.markdown:
            Path(args.markdown).write_text(markdown(std, results, waived, files, git("rev-parse", "HEAD").strip()),
                                           encoding="utf-8")
            print("wrote " + args.markdown)
        lines.append("- ok: full audit, %d issues in %d files (never fails)" % (len(results), len({i.path for i in results})))
        failed = False
    else:
        try:
            changed = changed_lines(args.base, args.committed)
        except RuntimeError as e:
            sys.exit("design_check: %s" % e)
        new = [i for i in results if i.line in changed.get(i.path, ())]
        old = len(results) - len(new)
        errors = [i for i in new if i.rule.startswith("D")]
        for i in sorted(new, key=lambda i: (i.path, i.line)):
            say("error" if i.rule.startswith("D") else "warning", i)
            lines.append("- **%s**: %s:%d: %s %s" % ("error" if i.rule.startswith("D") else "warning",
                                                     i.path, i.line, i.rule, i.msg))
        touched = sum(len(v) for v in changed.values())
        if not changed:
            msg = "no UI lines changed"
        elif errors:
            msg = None
        else:
            msg = ("1 changed UI line meets the design standard" if touched == 1 else
                   "%d changed UI lines meet the design standard" % touched)
        if msg:
            print("ok: " + msg)
            lines.append("- ok: " + msg)
        else:
            print("design: %d issue%s on changed lines. Rules: docs/DESIGN.md; a deliberate exception "
                  "gets a `design-ok: <reason>` comment on the line" % (len(errors), "" if len(errors) == 1 else "s"))
        note = ("older issues in the UI: %d in %d files, not counted (python3 tools/design_check.py --all)"
                % (old, len({i.path for i in results if i.line not in changed.get(i.path, ())})))
        print("note: " + note)
        lines.append("- note: " + note)
        failed = bool(errors)

    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as f:
            f.write("## Design checks\n\n" + "\n".join(lines) + "\n")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
