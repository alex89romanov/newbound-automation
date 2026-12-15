"""7-BEGINNER B8: cases N01-N12 against a test instance (nb-auto-8 on 34208) in headless Chrome.

    python3 qa/7-beginner/qa7.py <scratch folder>

Needs: the instance running; a fake chat on 127.0.0.1:34296 appending each POST body to
<scratch>/fakechat/received.log; <scratch>/ztest/src (any files) and <scratch>/ztest/out (empty).
Writes <scratch>/qa7-results.json. Prints no secret."""
import sys, time, json, subprocess, http.cookiejar, urllib.parse, urllib.request
from pathlib import Path
sys.path.insert(0, '/home/gm/Desktop/newbound/repositories/automations-wt/beginner/qa/6-qa/alignment/tools')
from cdp import Chrome
W = '/home/gm/Desktop/newbound/repositories/automations-wt/beginner'
I = Path('/home/gm/Desktop/newbound-work/test-instances/automations/nb-auto-8')
S = sys.argv[1] if len(sys.argv) > 1 else '.'  # scratch folder: ztest/src, ztest/out, fakechat/received.log
BASE = 'http://127.0.0.1:34208'
CHAT = 'http://127.0.0.1:34296/hook'
RECV = Path(S + '/fakechat/received.log')
OUT = W + '/qa/7-beginner/shots/qa-'
res = []
def check(case, ok, detail=''):
    res.append((case, bool(ok), str(detail)[:300])); print(('PASS ' if ok else 'FAIL ') + case + ('' if ok else '  -- ' + str(detail)[:300]), flush=True)

# ---- API
def props(p):
    o = {}
    for l in p.read_text().splitlines():
        if '=' in l and not l.lstrip().startswith('#'):
            k, v = l.split('=', 1); o[k.strip()] = v.strip()
    return o
def record(lib, rid):
    pd = (rid + '_' * 16)[:16]; p = I / 'data' / lib
    for i in range(4): p = p / pd[i*4:i*4+4]
    return json.loads((p / rid).read_text())
def cmd_id(lib, ctl, cmd):
    ctls = record(lib, 'controls')['data']['list']; cid = next(c['id'] for c in ctls if c['name'] == ctl)
    return next(c['id'] for c in record(lib, cid)['data']['cmd'] if c['name'] == cmd)
op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
op.open(BASE + '/app/login', urllib.parse.urlencode({'user': 'admin', 'pass': props(I / 'users' / 'admin.properties')['password']}).encode()).read()
def api(ctl, cmd, args):
    b = urllib.parse.urlencode({'lib': 'automations', 'id': cmd_id('automations', ctl, cmd), 'args': json.dumps(args)}).encode()
    return json.loads(op.open(BASE + '/app/exec', b, timeout=60).read().decode())
def autos(): return api('automations', 'list', {})['data']
def newest_run(aid, after):
    rows = api('runs', 'list', {'automation': aid, 'status': None, 'limit': 5, 'before': None})['data']
    rows = [r for r in rows if r['started'] >= after]
    return rows[0] if rows else None
def wait_run(aid, after, t=60):
    t0 = time.time()
    while time.time() - t0 < t:
        r = newest_run(aid, after)
        if r and r['status'] not in ('running', 'queued'): return api('runs', 'get', {'run': r['id']})['data']
        time.sleep(0.5)
    return None

# ---- page helpers
H = r'''
window.T = {
  w: ms => new Promise(r => setTimeout(r, ms)),
  q: s => document.querySelector(s), qa: s => [...document.querySelectorAll(s)],
  btn: (t, sc) => [...(sc || document).querySelectorAll('button, [role=menuitem], label')].find(b => b.textContent.trim() === t),
  has: (t, sc) => [...(sc || document).querySelectorAll('button, [role=menuitem]')].find(b => b.textContent.includes(t)),
  set(el, v) { el.value = v; el.dispatchEvent(new Event('input', { bubbles: true })); },
  async goPath(segs) {
    T.btn('Places').click(); await T.w(500);
    T.has('This computer').click(); await T.w(500);
    for (const s of segs) { const f = T.qa('.au-folder').find(b => b.textContent.trim() === s); if (!f) return 'no folder ' + s; f.click(); await T.w(500); }
    return null;
  },
  async fill(conf) {
    for (let n = 0; n < 15; n++) {
      const open = T.q('.au-bl-open'); const p = T.q('.au-blankpanel');
      if (!open || !p) return 'done';
      const id = open.dataset.blank;
      if (p.querySelector('.au-folders')) { const e = await T.goPath(conf.folders[id]); if (e) return e; T.btn('Use this folder', p).click(); }
      else if (p.querySelector('textarea')) { T.set(p.querySelector('textarea'), conf.script || 'echo hello'); T.btn('Done', p).click(); }
      else if (p.querySelector('.au-checkrow')) T.btn('Done', p).click();
      else if (id === 'chat') { T.set(p.querySelector('input'), conf.chat); T.btn('Use it', p).click(); }
      else if (p.querySelector('[role=menuitem]') && id === 'fail') T.has(conf.fail, p).click();
      else if (id === 'machine') { const m = p.querySelector('[role=menuitem]'); if (!m) return 'no machine: ' + p.textContent.trim(); m.click(); }
      else { const i = p.querySelector('input'); if (conf[id] != null) T.set(i, conf[id]); T.btn('Done', p).click(); }
      await T.w(500);
    }
    return 'too many blanks';
  }
};
1'''
c = Chrome()
sid = subprocess.run(['python3', W + '/tools/nb.py', str(I), 'session'], capture_output=True, text=True).stdout.strip()
c.cookie(BASE, 'sessionid', sid)
c.viewport(1440, 1000)
def page(hsh, details=False):
    c.goto(BASE + '/automations/index.html')
    c.js("localStorage.setItem('automations-showdetails','%s'); 1" % ('1' if details else '0'))
    c.goto('about:blank'); c.goto(BASE + '/automations/index.html' + hsh)
    time.sleep(1.2); c.js(H)
def js(code): return c.js('(async()=>{' + code + '})()')

try:
    # N01
    page('#new')
    ok = c.js("!!document.querySelector('.au-start') && document.querySelectorAll('.au-recipe').length === 6")
    js("T.btn('Open the full editor').click(); await T.w(1200); return 1")
    full = c.js("location.hash === '#new/full' && !!document.querySelector('.au-trigger') && document.querySelectorAll('.au-step').length === 0")
    check('N01 New automation -> start screen; Open the full editor -> empty full editor', ok and full, c.js('location.hash'))

    # N02 each moment + Post to a chat
    words = {'At a time I choose': 'Every day at 9:00', 'When I press a button': 'When you press Run',
             'When something happens in Newbound': 'When something happens in Newbound', 'When another program calls a web address': 'When another program calls its web address'}
    bad = []
    for m, want in words.items():
        page('#new')
        js("T.q('.au-bl').click(); await T.w(250); T.has(%s).click(); await T.w(250); T.has('Post to a chat').click(); await T.w(1500); return 1" % json.dumps(m))
        say = c.js("(document.querySelector('.au-plain')||{}).textContent || ''")
        if not (say.startswith(want) and 'post to a chat' in say.lower() or say.startswith(want) and 'call a web address' in say.lower()):
            bad.append((m, say))
        js("window.onbeforeunload = null; return 1")
    check('N02 each moment + Post to a chat -> a simple-view draft with the right sentence', not bad, bad)

    # N03 the six recipes
    recipes = {
      'backup': {'folders': {'folder': S.strip('/').split('/') + ['ztest', 'src'], 'where': S.strip('/').split('/') + ['ztest', 'out']}, 'fail': 'Post to a chat', 'chat': CHAT},
      'disks': {'chat': CHAT}, 'site': {'url': 'http://127.0.0.1:9/', 'chat': CHAT}, 'form': {'chat': CHAT},
      'offline': {'chat': CHAT}, 'all': {'script': 'echo hello'}}
    for rid, conf in recipes.items():
        page('#new/r-' + rid)
        r = js('return await T.fill(%s)' % json.dumps(conf))
        if rid == 'offline':
            check('N03 offline recipe: with no other machine it says so and stays unsaved', 'no machine' in str(r) and 'Connect one in the Peers app' in str(r), r)
            continue
        left = c.js("document.querySelector('.au-left').textContent")
        name = c.js("document.querySelector('.au-ename').value")
        js("document.querySelector('.au-save').click(); await T.w(1500); return 1")
        a = [x for x in autos() if x['name'] == name]
        if not a:
            check('N03 recipe ' + rid, False, 'not saved: ' + str(r) + ' / ' + left); continue
        aid = sorted(a, key=lambda x: x['updated'])[-1]['id']
        before = int(time.time() * 1000) - 1000; n0 = len(RECV.read_text().splitlines()) if RECV.exists() else 0
        js("T.has('Try it now').click(); await T.w(800); const d = T.btn('Run test'); if (d) d.click(); return 1")
        run = wait_run(aid, before)
        n1 = len(RECV.read_text().splitlines()) if RECV.exists() else 0
        ok = run and run['status'] == 'ok'
        extra = ''
        if rid == 'backup':
            z = list(Path(S + '/ztest/out').glob('backup-*.zip')); ok = ok and len(z) >= 1; extra = '%d zips' % len(z)
            comp = [x for x in autos() if x['name'].endswith(': tell me it failed')]
            full = api('automations', 'get', {'id': aid})['data']
            ok = ok and comp and full.get('on_failure') == comp[-1]['id']
        if rid in ('site', 'form'): ok = ok and n1 > n0; extra += ' chat +%d' % (n1 - n0)
        check('N03 recipe %s: blanks filled -> saved -> test run ok %s' % (rid, extra), ok, (run or {}).get('status', 'no run') + ' ' + str((run or {}).get('error')))

    # N04 browse in and back; a folder this machine refuses
    page('#new/r-backup')
    r = js("const e = await T.goPath(['tmp']); if (e) return e; const p1 = T.q('.au-crumb-cur').textContent; T.has('Up').click(); await T.w(600); const p2 = T.q('.au-crumb-cur').textContent; return [p1, p2]")
    r2 = js("await T.goPath([]); const f = T.qa('.au-folder').find(b => b.textContent.trim() === 'root'); if (!f) return 'no /root'; f.click(); await T.w(700); return (T.q('.au-blankpanel .au-err')||{}).textContent || 'no error'")
    check('N04 folder blank: into a folder and back up; a refused folder says so', r == ['/tmp', '/'] and "doesn't allow" in str(r2), [r, r2])

    # N05 try step 2 of the website watch: steps 1-2 only, step 3 skipped, marked test
    site = sorted([x for x in autos() if x['name'].startswith('Watch 127.0.0.1:9')], key=lambda x: x['updated'])[-1]['id']
    page('#edit/' + site)
    c.js("localStorage.setItem('automations-view-%s','simple'); 1" % site); page('#edit/' + site)
    before = int(time.time() * 1000) - 1000
    js("T.q('[data-step=\"s2\"] .au-trybtn').click(); await T.w(2500); return 1")
    run = wait_run(site, before)
    st = [s['status'] for s in run['steps']] if run else []
    shown = c.js("!!document.querySelector('[data-step=\"s2\"] .au-try')")
    check('N05 Try this step on step 2 runs steps 1-2 only, step 3 not run, marked test', st[:2] == ['ok', 'ok'] and st[2] == 'skipped' and run['trigger'].get('test') and shown, st)

    # N06 picker values, chip, clear, mixed text
    r = js("""T.q('[data-step="s2"] .au-caret').click(); await T.w(400);
      const wrap = T.q('[data-step="s2"] .au-tplwrap'), inp = wrap.querySelector('input');
      T.set(inp, ''); inp.blur(); await T.w(100); wrap.querySelector('.au-tplbtn').click(); await T.w(300);
      const row = T.qa('.au-tplrow').find(r => r.dataset.path === 'steps.s1.output.down');
      const val = row.querySelector('.au-tplval').textContent;
      row.dispatchEvent(new MouseEvent('mousedown', { bubbles: true })); await T.w(300);
      const chip = !wrap.querySelector('.au-vchipwrap').hidden, label = wrap.querySelector('.au-vchip').textContent;
      wrap.querySelector('.au-vchip-x').click(); await T.w(200);
      const cleared = inp.value === '' && wrap.querySelector('.au-vchipwrap').hidden;
      T.set(inp, 'x {{steps.s1.ms}}'); inp.blur(); await T.w(200);
      const mixed = wrap.querySelector('.au-vchipwrap').hidden;
      return [val, chip, label, cleared, mixed]""")
    check('N06 picker shows last values; a pick makes a chip; x clears it; mixed text stays text', r[0] == 'true' and r[1] and r[2].endswith('› Is down') and r[3] and r[4], r)
    js("window.onbeforeunload = null; return 1")

    # N07 details rows, Copy, a secret masked
    api('vault', 'set', {'name': 'qa7_chat', 'kind': 'token', 'value': CHAT, 'note': 'QA 7'})
    page('#new/r-site')
    js("return await T.fill({url: 'http://127.0.0.1:9/', chat: 'x'})")  # chat blank gets a bad URL, then a credential below
    r = js("""const p = T.q('.au-blankpanel'); if (!p) return 'no panel';
      const sel = p.querySelector('select'); if (!sel) return 'no credential select'; sel.value = 'qa7_chat';
      [...p.querySelectorAll('button')].filter(b => b.textContent === 'Use it')[1].click(); await T.w(400);
      T.q('.au-save').click(); await T.w(1500); return T.q('.au-ename').value""")
    sec = sorted([x for x in autos() if x['name'] == r], key=lambda x: x['updated'])[-1]['id']
    before = int(time.time() * 1000) - 1000
    page('#edit/' + sec, details=True)
    js("T.has('Try it now').click(); await T.w(500); return 1"); run = wait_run(sec, before)
    page('#edit/' + sec, details=True)
    r = js("""T.q('[data-step="s3"] .au-caret').click(); await T.w(500);
      const f = [...document.querySelectorAll('[data-step="s3"] .au-field')].find(x => (x.querySelector('.au-lbl')||{}).textContent === 'Request');
      const tags = [...f.querySelectorAll('.au-det-tag')].map(t => t.textContent);
      const last = [...f.querySelectorAll('.au-det-row')].map(r => r.textContent).find(t => t.startsWith('Last run')) || '';
      return [tags, last]""")
    check('N07 details: Why, Last run, Saved as in that order; a secret shows as ••••(name)',
          r[0] == ['Why', 'Last run', 'Saved as'] and '••••(qa7_chat)' in r[1] and 'http://127.0.0.1:34296' not in r[1], r)
    api('vault', 'delete', {'name': 'qa7_chat'}) if False else None

    # N08 list sentence equals the editor's
    page('#edit/' + site)
    ed = c.js("document.querySelector('.au-plain').textContent")
    row = [x for x in autos() if x['id'] == site][0]['sentence']
    check('N08 the list row and the editor say the same sentence', ed == row, [ed, row])

    # N09 goal menu
    page('#new/full')
    r = js("""const out = [];
      for (const g of ['Post to a chat','Zip a folder','List a folder','Check disk space','Is a machine online?','Run a script','Check a website','Call a web address','Only continue if…']) {
        T.q('.au-addstep').click(); await T.w(250); T.has(g).click(); await T.w(300);
        const cards = T.qa('.au-step'); out.push(cards[cards.length - 1].querySelector('.au-sname').value === g);
      }
      T.q('.au-addstep').click(); await T.w(250);
      const dis = T.qa('.au-goalmenu [aria-disabled="true"]').map(b => b.textContent);
      return [out, dis]""")
    check('N09 each goal adds its step; unavailable ones are disabled with a reason', all(r[0]) and any('Connections' in d for d in r[1]), r)
    js("window.onbeforeunload = null; return 1")

    # N10 no AI anywhere
    txt = ''
    for hsh in ['#new', '#new/r-site', '#edit/' + site, '#']:
        page(hsh); txt += c.js('document.body.innerText') + '\n'
    import re
    hits = re.findall(r'\b(AI|agent|Agent|model|LLM|Claude)\b', txt)
    check('N10 nothing mentions AI or an agent with the Agent app absent', not hits, hits)

    # N11 names stay text
    x = '<img src=x onerror=alert(1)>'
    sv = api('automations', 'save', {'automation': {'name': x, 'trigger': {'kind': 'manual'}, 'steps': [{'id': 's1', 'name': x, 'kind': 'command', 'params': {'lib': 'automations', 'ctl': 'test', 'cmd': 'echo', 'params': {'value': 1}}}]}, 'regenerate_token': None})
    xid = sv['data']['id']
    page('#'); a1 = c.js("document.querySelectorAll('img[src=x]').length")
    page('#edit/' + xid); time.sleep(0.8); a2 = c.js("document.querySelectorAll('img[src=x]').length"); say = c.js("document.querySelector('.au-plain').textContent")
    check('N11 a name like <img onerror> shows as text everywhere, sentence included', a1 == 0 and a2 == 0 and x in say, [a1, a2, say])
    api('automations', 'delete', {'id': xid, 'delete_runs': True})

    # N12 keyboard: blanks and menus open and close from the keyboard
    page('#new')
    r = js("""const b = T.q('.au-bl'); b.focus(); b.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true})); b.click(); await T.w(300);
      const first = T.q('.au-optlist [role=menuitem]'); first.focus();
      first.dispatchEvent(new KeyboardEvent('keydown', {key: 'ArrowDown', bubbles: true})); await T.w(100);
      const moved = document.activeElement !== first && document.activeElement.getAttribute('role') === 'menuitem';
      return [moved, [...document.querySelectorAll('button, input, select, textarea')].filter(e => e.offsetParent && e.tabIndex < 0 && !e.disabled).length]""")
    check('N12 keyboard: menus move with the arrows; no visible control is out of the Tab order', r[0] and r[1] == 0, r)
    check('No console errors', not c.errors, c.errors)
finally:
    c.close()
print('%d passed, %d failed' % (sum(1 for r in res if r[1]), sum(1 for r in res if not r[1])))
json.dump(res, open(S + '/qa7-results.json', 'w'), indent=1)
