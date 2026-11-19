#!/usr/bin/env python3
"""Group audit failures across states; A8 signature drift; gap families."""
import json, re, sys
from collections import defaultdict

res = json.load(open(sys.argv[1]))
mode = sys.argv[2] if len(sys.argv) > 2 else 'fails'


def norm(m):
    m = re.sub(r'-?\d+(\.\d+)?', '#', m)
    return m[:220]


if mode == 'fails':
    g = defaultdict(list)
    for r in res:
        for f in r['fails']:
            el = re.sub(r'"[^"]*"', '', f['el'])
            g[(f['rule'], el[:90], norm(f['msg'])[:160])].append((r['state'], f['msg']))
    for k in sorted(g, key=lambda k: (k[0], -len(g[k]))):
        v = g[k]
        print(f"[{k[0]}] x{len(v)} {k[1]}\n    {v[0][1][:330]}\n    states: {', '.join(sorted(set(s for s, _ in v)))[:400]}")
    errs = [(r['state'], e) for r in res for e in r.get('errors', [])]
    xss = [(r['state'], e) for r in res for e in r.get('xss', [])]
    print('console errors:', len(errs), errs[:5])
    print('xss:', xss[:5])
    print('states:', len(res), 'with fails:', sum(1 for r in res if r['fails']))
elif mode == 'sigs':
    allsig = defaultdict(dict)
    for r in res:
        for k, v in r['sigs'].items():
            for s, d in v.items():
                sel = k.split(' ')[0]
                if sel not in ('.au-st', '.au-chip', '.au-btn', '.au-in', '.au-more', '.au-iconbtn', '.au-tg', '.au-dot', '.au-k', '.au-link', '.au-seg', '.au-mi', '.au-dlg-close'):
                    s = s.split(' | ', 1)[1]
                allsig[k].setdefault(s, []).append(r['state'] + ': ' + d)
    for k in sorted(allsig):
        if len(allsig[k]) > 1:
            print('==', k)
            for s, where in allsig[k].items():
                print('   ', s, '\n       e.g.', where[0][:120], f'(+{len(where) - 1})')
elif mode == 'gaps':
    allg = defaultdict(lambda: defaultdict(set))
    for r in res:
        for k, v in r['gaps'].items():
            for g, n in v.items():
                allg[k][g].add(r['state'])
    for k in sorted(allg):
        if len(allg[k]) > 1:
            print(k, {g: len(s) for g, s in allg[k].items()})
elif mode == 'info':
    allinfo = defaultdict(set)
    for r in res:
        for i in r['info']:
            allinfo[i].add(r['state'])
    for i in sorted(allinfo):
        print(i, len(allinfo[i]), sorted(allinfo[i])[:3])
