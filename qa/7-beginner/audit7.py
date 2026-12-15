"""7-BEGINNER B9: the polish audit. Every new screen and state at 1440, 768 and 375 wide and at
zoom 2: no sideways scroll, no overlap between neighbours (per line fragment), every button and
one-line field 34px high, no text clipped without an ellipsis. Needs nb-auto-8 on 34208 and an
automation with the website recipe's three steps (SITE below).

    python3 qa/7-beginner/audit7.py
"""
import sys, time, json, subprocess
sys.path.insert(0, __file__.rsplit('/qa/', 1)[0] + '/qa/6-qa/alignment/tools')
from cdp import Chrome
W = __file__.rsplit('/qa/', 1)[0]
I = '/home/gm/Desktop/newbound-work/test-instances/automations/nb-auto-8'
BASE = 'http://127.0.0.1:34208'
SITE = sys.argv[1] if len(sys.argv) > 1 else 'juqoiy1a2795afc43m48'
sid = subprocess.run(['python3', W + '/tools/nb.py', I, 'session'], capture_output=True, text=True).stdout.strip()
W8 = "const w=ms=>new Promise(r=>setTimeout(r,ms));"
STATES = [
  ('1-start', '#new', ''),
  ('2-start-moment', '#new', "document.querySelector('.au-bl').click(); await w(300);"),
  ('3-start-goal', '#new', "document.querySelector('.au-bl').click(); await w(200); [...document.querySelectorAll('.au-optlist .au-kindrow')].find(b=>b.textContent.includes('At a time')).click(); await w(300);"),
  ('4-recipe-site', '#new/r-site', ''),
  ('5-recipe-backup-folder', '#new/r-backup', "await w(800); const h=[...document.querySelectorAll('.au-folder')].find(b=>b.textContent==='Home'); h&&h.click(); await w(800);"),
  ('6-simple-try', '#edit/' + SITE, "localStorage.setItem('automations-view-" + SITE + "','simple'); await w(100); document.querySelector('[data-step=\"s1\"] .au-trybtn').click(); await w(2500);"),
  ('7-picker', '#edit/' + SITE, "await w(500); document.querySelector('[data-step=\"s1\"] .au-trybtn').click(); await w(2500); document.querySelector('[data-step=\"s2\"] .au-caret').click(); await w(400); document.querySelector('[data-step=\"s2\"] .au-tplwrap input').value=''; document.querySelector('[data-step=\"s2\"] .au-tplbtn').click(); await w(400);"),
  ('8-chip', '#edit/' + SITE, "await w(500); document.querySelector('[data-step=\"s2\"] .au-caret').click(); await w(500);"),
  ('9-details', '#edit/' + SITE, "await w(500); const sw=document.querySelector('.titlebar .au-details-in'); if(!sw.checked) sw.click(); await w(200); document.querySelector('[data-step=\"s1\"] .au-trybtn').click(); await w(2500); document.querySelector('[data-step=\"s1\"] .au-caret').click(); await w(500);"),
  ('10-full-view', '#edit/' + SITE, ''),
  ('11-list', '#', ''),
]
STATES += [
  ('12-recipe-disks', '#new/r-disks', "await w(300); [...document.querySelectorAll('.au-bl')].find(b=>b.dataset.blank==='every').click(); await w(300);"),
  ('13-recipe-all-script', '#new/r-all', ''),
  ('14-recipe-backup-fail', '#new/r-backup', "await w(300); [...document.querySelectorAll('.au-bl')].find(b=>b.dataset.blank==='fail').click(); await w(300);"),
  ('15-add-step-menu', '#edit/' + SITE, "await w(400); document.querySelector('.au-addstep').click(); await w(300);"),
  ('16-details-full', '#edit/' + SITE, "await w(400); const sw=document.querySelector('.titlebar .au-details-in'); if(!sw.checked) sw.click(); document.querySelector('[data-step=\"s3\"] .au-caret').click(); await w(500);"),
]
AUDIT = r'''(() => {
  const vis = e => { const r = e.getBoundingClientRect(); const cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none' && e.offsetParent !== null; };
  const name = e => (e.className && e.className.baseVal === undefined ? '.' + String(e.className).trim().split(/\s+/).join('.') : e.tagName) + ' "' + (e.textContent || '').trim().slice(0, 30) + '"';
  const out = [];
  const se = document.querySelector('.au-scroll');
  if (document.documentElement.scrollWidth > innerWidth + 1) out.push('page scrolls sideways ' + document.documentElement.scrollWidth + '>' + innerWidth);
  if (se && se.scrollWidth > se.clientWidth + 1) out.push('content scrolls sideways ' + se.scrollWidth + '>' + se.clientWidth);
  const groups = ['.au-sentence', '.au-sentence-foot', '.au-step-head', '.au-try-head', '.au-try-row', '.au-det-row', '.au-tplrow', '.au-crumbs', '.au-own', '.au-blankrow', '.au-ebar', '.au-ebar-r', '.au-start-top', '.au-kindrow', '.au-scratch', '.au-row'];
  for (const g of groups) for (const box of document.querySelectorAll(g)) {
    if (!vis(box)) continue;
    const kids = [...box.children].filter(vis);
    for (let i = 0; i < kids.length; i++) for (let j = i + 1; j < kids.length; j++) {
      let ox = 0, oy = 0;
      for (const a of kids[i].getClientRects()) for (const b of kids[j].getClientRects()) {
        const x = Math.min(a.right, b.right) - Math.max(a.left, b.left), y = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
        if (x > 1 && y > 1) { ox = x; oy = y; }
      }
      if (ox > 1 && oy > 1) out.push('overlap in ' + g + ': ' + name(kids[i]) + ' / ' + name(kids[j]) + ' (' + Math.round(ox) + 'x' + Math.round(oy) + ')');
    }
  }
  for (const b of document.querySelectorAll('.au-btn:not(.au-btn-sm):not(.au-iconbtn), .au-in:not(textarea):not(.au-ename)')) {
    if (!vis(b)) continue;
    const h = Math.round(b.getBoundingClientRect().height / (parseFloat(document.body.style.zoom) || 1));
    if (h !== 34) out.push('height ' + h + ' not 34: ' + name(b));
  }
  for (const e of document.querySelectorAll('.au-start *, .au-recipe-card *, .au-plain, .au-try *, .au-det *, .au-tplpick *, .au-step-head *, .au-goalmenu *')) {
    if (!vis(e) || e.children.length) continue;
    const cs = getComputedStyle(e);
    if (e.scrollWidth > e.clientWidth + 1 && cs.textOverflow !== 'ellipsis' && cs.overflowX !== 'auto' && cs.overflowX !== 'scroll' && e.tagName !== 'INPUT' && e.tagName !== 'TEXTAREA' && e.tagName !== 'SELECT')
      out.push('clipped text: ' + name(e));
  }
  return [...new Set(out)];
})()'''
c = Chrome(); found = {}
try:
    c.cookie(BASE, 'sessionid', sid)
    for width, height, zoom in [(1440, 1000, 1), (768, 1000, 1), (375, 812, 1), (1440, 1000, 2)]:
        c.viewport(width, height)
        for name, hsh, setup in STATES:
            c.goto(BASE + '/automations/index.html')
            c.js("localStorage.setItem('automations-showdetails','0'); localStorage.setItem('automations-view-" + SITE + "','" + ('full' if name in ('10-full-view', '16-details-full') else 'simple') + "'); 1")
            c.goto('about:blank'); c.goto(BASE + '/automations/index.html' + hsh)
            time.sleep(1.3)
            if zoom != 1: c.js("document.body.style.zoom='%d'; 1" % zoom)
            if setup: c.js("(async()=>{" + W8 + setup + " return 1;})()")
            time.sleep(0.5)
            for p in c.js(AUDIT) or []:
                found.setdefault(p, []).append('%s@%d%s' % (name, width, 'x2' if zoom != 1 else ''))
    print('console errors:', c.errors[:5])
finally:
    c.close()
for k, v in sorted(found.items()):
    print('-', k, '::', ', '.join(v[:6]) + (' …+%d' % (len(v) - 6) if len(v) > 6 else ''))
print(len(found), 'distinct problems')
