#!/usr/bin/env python3
"""Run the alignment audit over states × widths × details.

    python3 run.py <instance> <worktree> <states.json> <outdir> [--only name,..] [--widths 375,768,1440] [--zoom]
"""
import json, os, subprocess, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from cdp import Chrome

HERE = Path(__file__).parent
inst, wt, states_file, outdir = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4])
args = sys.argv[5:]
only = None; css = None; widths = [375, 768, 1440]; zoom = False; details_modes = [False, True]; shots = True
i = 0
while i < len(args):
    if args[i] == '--only': only = args[i + 1].split(','); i += 2
    elif args[i] == '--widths': widths = [int(x) for x in args[i + 1].split(',')]; i += 2
    elif args[i] == '--zoom': zoom = True; i += 1
    elif args[i] == '--details': details_modes = [args[i + 1] == 'on']; i += 2
    elif args[i] == '--noshots': shots = False; i += 1
    elif args[i] == '--css': css = Path(args[i + 1]).read_text(); i += 2
    else: sys.exit('bad arg ' + args[i])
outdir.mkdir(parents=True, exist_ok=True)
cfg = dict(l.split('=', 1) for l in (inst / 'config.properties').read_text().splitlines() if '=' in l)
base = f"http://127.0.0.1:{cfg['http_port']}"
sid = subprocess.run([sys.executable, str(wt / 'tools' / 'nb.py'), str(inst), 'session'], capture_output=True, text=True).stdout.strip()
AUDIT = (HERE / 'audit.js').read_text()
HELP = (HERE / 'helpers.js').read_text()
states = json.loads(states_file.read_text())

c = Chrome()
c.cookie(base, 'sessionid', sid)
results = []
try:
    for st in states:
        if only and st['name'] not in only:
            continue
        for w in st.get('widths', widths):
            for det in st.get('details', details_modes):
                for z in ([1, 2] if zoom else [1]):
                    hgt = 812 if w <= 400 else 900
                    vw = w
                    c.viewport(vw, hgt)
                    c.goto(base + '/app/index.html')
                    c.js(f"localStorage.setItem('automations-showdetails', '{1 if det else 0}')")
                    c.goto(base + '/automations/index.html' + st.get('hash', ''))
                    ok = c.wait("document.querySelector('.au-page') && getComputedStyle(document.querySelector('.au-page')).display !== 'none' && document.querySelector('.au-view') && document.querySelector('.au-tab-' + (location.hash.split('/')[0].replace('#','') || 'automations').replace('new','automations').replace('edit','automations') + ' .au-view') && document.querySelector('.au-tab-' + (location.hash.split('/')[0].replace('#','') || 'automations').replace('new','automations').replace('edit','automations') + ' .au-view').children.length > 0", 15)
                    time.sleep(0.6)
                    if css:
                        c.js("(function(){var s=document.createElement('style');s.textContent=" + json.dumps(css) + ";document.body.appendChild(s);})()")
                        time.sleep(0.2)
                    if z == 2:
                        c.js("document.body.style.zoom = 2")
                        time.sleep(0.3)
                    err = None
                    if st.get('setup'):
                        try:
                            c.js(HELP + '\n(async function(){' + st['setup'] + '})()')
                        except Exception as e:
                            err = str(e)[:300]
                    time.sleep(st.get('settle', 0.5))
                    tag = f"{st['name']}-{w}{'-details' if det else ''}{'-z2' if z == 2 else ''}"
                    try:
                        r = json.loads(c.js(AUDIT))
                    except Exception as e:
                        r = {'fails': [{'rule': 'audit', 'el': '', 'msg': str(e)[:300]}], 'info': [], 'gaps': {}, 'sigs': {}, 'xss': []}
                    if err:
                        r['fails'].insert(0, {'rule': 'setup', 'el': '', 'msg': err})
                    if not ok:
                        r['fails'].insert(0, {'rule': 'setup', 'el': '', 'msg': 'page not ready'})
                    r['errors'] = c.errors[:]; c.errors.clear()
                    r['state'] = tag
                    if shots:
                        c.shot(str(outdir / (tag + '.jpg')))
                    results.append(r)
                    print(f"{tag}: {len(r['fails'])} fails, {r.get('n')} els" + (' ERR ' + '; '.join(r['errors'])[:200] if r['errors'] else ''), flush=True)
finally:
    c.close()
(outdir / 'results.json').write_text(json.dumps(results, indent=0))
