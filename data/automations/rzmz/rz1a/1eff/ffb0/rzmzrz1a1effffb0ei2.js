// automations.automations — the Automations page (session 4).
// One page, four tabs (Automations · Runs · Credentials · Connections) and
// the editor, routed by the URL hash. Built from the approved mockup
// (qa/4-ui/mockup.html). Untrusted text (names, outputs, MCP tool data,
// peer names) only ever goes in with textContent: see h() below.
var me = this;
var ME = document.getElementById(me.UUID);
var ROOT = ME.querySelector('.au-page');
var UI = null;

// ---------------------------------------------------------------- DOM

// h('div', {class, text, on: {click}, …attributes}, …children). Strings
// become text nodes, never HTML.
function h(tag, props) {
  var e = document.createElement(tag);
  if (props) for (var k in props) {
    var v = props[k];
    if (v == null || v === false) continue;
    if (k === 'class') e.className = kitClass(v);
    else if (k === 'text') e.textContent = v;
    else if (k === 'on') { for (var ev in v) e.addEventListener(ev, v[ev]); }
    else if (k === 'value') e.value = v;
    else if (k === 'checked' || k === 'disabled' || k === 'hidden' || k === 'selected' || k === 'readOnly') e[k] = true;
    else if (k === 'style') e.style.cssText = v;
    else if (k === 'dataset') { for (var d in v) e.dataset[d] = v[d]; }
    else e.setAttribute(k, v === true ? '' : v);
  }
  for (var i = 2; i < arguments.length; i++) add(e, arguments[i]);
  return e;
}
// The kit's parts (docs/kit.md) under the page's own names: a field is the
// kit's nb-input, a field label nb-label, a button nb-btn (main, secondary,
// quiet, danger) or nb-ib, so a theme reaches every one of them.
function kitClass(v) {
  var c = ' ' + v + ' ';
  var out = v;
  if (/ au-(in|ta) /.test(c)) out += ' nb-input';
  if (/ au-lbl /.test(c)) out += ' nb-label';
  if (/ au-btn /.test(c) && !/ nb-(btn|ib) /.test(c)) {
    if (/ au-iconbtn /.test(c)) out += ' nb-ib';
    else out += ' nb-btn ' + (/ au-primary /.test(c) ? 'main' : / au-danger-btn /.test(c) ? 'danger' : / au-outline /.test(c) ? 'secondary' : 'quiet');
  }
  return out;
}
// add(parent, …children): arrays flatten, null/false skip, strings are text.
function add(e) {
  for (var i = 1; i < arguments.length; i++) {
    var c = arguments[i];
    if (c == null || c === false) continue;
    if (Array.isArray(c)) { c.forEach(function(x) { add(e, x); }); continue; }
    e.appendChild(typeof c === 'object' ? c : document.createTextNode(String(c)));
  }
  return e;
}
function clear(e) { while (e.firstChild) e.removeChild(e.firstChild); return e; }
var SVGNS = 'http://www.w3.org/2000/svg';
function ic(name, cls) {
  var s = document.createElementNS(SVGNS, 'svg');
  s.setAttribute('class', 'au-i' + (cls ? ' ' + cls : ''));
  s.setAttribute('aria-hidden', 'true');
  var u = document.createElementNS(SVGNS, 'use');
  u.setAttribute('href', '#au-i-' + name);
  s.appendChild(u);
  return s;
}
// A technical name lives only in an ⓘ (DESIGN.md §X.13, Alex's pick Dec 29):
// the kit's ⓘ, shown with Show details, holding the name with Copy.
// name: what the ⓘ is about; title: the line's title ("Saved as" by default).
function key(t, name, title, text) {
  return info({ name: name || t, text: text || 'Its name where it’s saved, for {{…}} references and the JSON.', details: [{ title: title || 'Saved as', value: t }] });
}
// A row's name, and its ID in an ⓘ: the name ellipsizes.
function nameKey(cls, text, k, title, what) {
  return h('div', { class: cls + ' au-nk', title: title || text }, h('span', { class: 'au-ntext' }, text),
    info({ name: text, text: 'Its ID names it in the store.', details: [{ title: (what || 'ID'), value: k }] }));
}
// HTML-escape, only for the kit's own helpers that take HTML (snackbar, confirm).
function esc(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, function(c) {
    return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
  });
}
// A confirmation at the bottom (the kit's toast, DESIGN.md §X.21): plain
// text, so nothing needs escaping. o: {action, onAction} for one quiet button.
function toast(text, o) { if (UI) UI.toast(String(text), o); }
// Toasts only confirm something you did (DESIGN.md §X.21). An error shows
// where it happened: on its field (§X.11), in the state (§X.19), or as one
// line in --danger-text right next to what failed, read out as an alert. A
// new one there replaces the old.
function errAfter(el, text) {
  if (!el || !el.parentNode) return null;
  var next = el.nextElementSibling;
  if (next && next.classList.contains('au-errafter')) next.remove();
  if (!text) return null;
  var p = h('p', { class: 'au-err au-errafter', role: 'alert' }, text);
  el.insertAdjacentElement('afterend', p);
  return p;
}
function btn(label, cls, onclick, icon) {
  return h('button', { type: 'button', class: 'au-btn' + (cls ? ' ' + cls : ''), on: { click: onclick } }, icon ? ic(icon) : null, label);
}
function iconBtn(icon, label, onclick, cls) {
  return h('button', { type: 'button', class: 'au-btn au-iconbtn' + (cls ? ' ' + cls : ''), 'aria-label': label, title: label, on: { click: onclick } }, ic(icon));
}
// The kit's switch (DESIGN.md §X.11): a <button role="switch">, with
// .checked and .disabled like the checkbox it replaces, so handlers read
// this.checked as before. words: shown after the switch (its name), or
// none (a table cell) and label names it. dataset keeps focus across redraws.
function swButton(checked, label, onchange, o) {
  o = o || {};
  var b = h('button', { type: 'button', class: 'nb-sw' + (o.cls ? ' ' + o.cls : ''), role: 'switch', 'aria-checked': checked ? 'true' : 'false',
    'aria-label': o.words ? null : label, dataset: o.dataset || null }, h('i', { 'aria-hidden': 'true' }), o.words ? h('span', null, o.words) : null);
  Object.defineProperty(b, 'checked', {
    get: function() { return b.getAttribute('aria-checked') === 'true'; },
    set: function(v) { b.setAttribute('aria-checked', v ? 'true' : 'false'); }
  });
  b.addEventListener('click', function(e) {
    e.stopPropagation();
    if (b.disabled || b.getAttribute('aria-disabled') === 'true') return;
    b.checked = !b.checked;
    if (onchange) onchange.call(b, e);
  });
  return b;
}
// The kit's checkbox row (DESIGN.md §X.11): a choice that waits for Save.
// The technical name (k) follows its words with Show details.
function ckBox(label, checked, onchange, o) {
  o = o || {};
  var c = h('input', { type: 'checkbox', class: 'nb-check', checked: checked, dataset: o.dataset || null, on: { change: onchange } });
  return h('label', { class: 'nb-check-l au-ck' }, c, h('span', null, label, o.k ? key(o.k, label) : null));
}
function tgSwitch(checked, label, onchange, cls) { return swButton(checked, label, onchange, { cls: cls }); }
function deep(o) { return o == null ? o : JSON.parse(JSON.stringify(o)); }

// ---------------------------------------------------------------- commands

// call(ctl, cmd, args, cb[, peer]): any automations command by name, through
// ../app/exec (the command's store id is read from its control, once).
// Pass every declared param: the platform refuses a missing one.
var CMDIDS = {};
function cmdId(ctl, cmd, cb) {
  var c = CMDIDS[ctl];
  if (c && c.map) { if (c.map[cmd]) cb(null, c.map[cmd]); else cb('This instance has no command automations.' + ctl + '.' + cmd + '.'); return; }
  if (c) { c.wait.push(function() { cmdId(ctl, cmd, cb); }); return; }
  c = CMDIDS[ctl] = { wait: [] };
  lookupID('automations', ctl, function(id) {
    json('../app/read', 'lib=automations&id=' + encodeURIComponent(id), function(r) {
      var waiting = c.wait; c.wait = [];
      if (!r || r.status !== 'ok' || !r.data) {
        delete CMDIDS[ctl];
        cb('Could not read automations.' + ctl + ': ' + ((r && r.msg) || 'no answer') + '.');
      } else {
        c.map = {};
        (r.data.cmd || []).forEach(function(x) { c.map[x.name] = x.id; });
        cmdId(ctl, cmd, cb);
      }
      waiting.forEach(function(f) { f(); });
    });
  });
}
function call(ctl, cmd, args, cb, peer) {
  args = Object.assign({ nn_sessionid: '' }, args || {});
  cmdId(ctl, cmd, function(err, id) {
    if (err) { cb({ status: 'err', msg: err }); return; }
    var prefix = peer ? '../peer/remote/' + encodeURIComponent(peer) + '/' : '../';
    json(prefix + 'app/exec', 'lib=automations&id=' + encodeURIComponent(id) + '&args=' + encodeURIComponent(JSON.stringify(args)),
      function(r) { cb(r || { status: 'err', msg: 'No answer from Newbound.' }); });
  });
}
// The two-level rule (00-COMMON 2.5): a sentence when the reply failed, at the
// top or inside data; null when it worked.
// The raw text behind an MCP error (mcp's `detail`): technical, so it shows only with the details
// switch on, on one line (the whole text on hover), so a failing server's row stays short.
function errDetail(d) { return d ? h('div', { class: 'au-errdetail', title: d }, d) : null; }
function fail(r) {
  if (!r) return 'No answer from Newbound.';
  if (r.status !== 'ok') return r.msg || 'Something went wrong.';
  if (r.data && typeof r.data === 'object' && !Array.isArray(r.data) && r.data.status === 'err') return r.data.msg || 'Something went wrong.';
  return null;
}

// ---------------------------------------------------------------- live events

// subscribe_event (api.js) needs the websocket open; it may not be yet, and
// it may reconnect later (the server forgets subscriptions then).
var SUBS = [], subSock = null;
function subscribe(app, event, cb) {
  SUBS.push({ app: app, event: event, cb: cb, sent: false });
  pumpSubs();
}
function pumpSubs() {
  if (typeof SOCK === 'undefined' || !SOCK || SOCK.readyState !== 1) return;
  if (subSock !== SOCK) { subSock = SOCK; SUBS.forEach(function(s) { s.sent = false; }); }
  SUBS.forEach(function(s) {
    if (s.sent) return;
    s.sent = true;
    if (!s.registered) { s.registered = true; subscribe_event(s.app, s.event, function(d) { s.cb(d); }); }
    else SOCK.send('sub ' + JSON.stringify({ app: s.app, event: s.event }));
  });
}
setInterval(pumpSubs, 1000);

// ---------------------------------------------------------------- time

var DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
var MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
function pad(n) { return (n < 10 ? '0' : '') + n; }
function hm(d) { return pad(d.getHours()) + ':' + pad(d.getMinutes()); }
function dayStart(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime(); }
// US order, like ui.when (Alex's pick, Dec 29): weekday, month, day, 24-hour time.
// Nov 19 · Nov 19, 2025 (the year only when it isn't this one)
function monthDay(d, year) { return MONTHS[d.getMonth()] + ' ' + d.getDate() + (year || d.getFullYear() !== new Date().getFullYear() ? ', ' + d.getFullYear() : ''); }
// Thu, Nov 19, 2026, 12:00:04 — the absolute time, for title attributes.
function absTime(ms) {
  if (!ms) return '';
  var d = new Date(ms);
  return DAYS[d.getDay()] + ', ' + monthDay(d, true) + ', ' + hm(d) + ':' + pad(d.getSeconds());
}
// 4 s ago · 12 min ago · 2 h ago · Yesterday 17:42 · Sun 03:00 · Nov 12
function relTime(ms, now) {
  now = now || Date.now();
  var s = Math.round((now - ms) / 1000);
  if (s < 60) return Math.max(0, s) + ' s ago';
  if (s < 3600) return Math.floor(s / 60) + ' min ago';
  var d = new Date(ms), today = dayStart(new Date(now));
  if (ms >= today) return Math.floor(s / 3600) + ' h ago';
  if (ms >= today - 86400000) return 'Yesterday ' + hm(d);
  if (ms >= today - 6 * 86400000) return DAYS[d.getDay()] + ' ' + hm(d);
  return monthDay(d);
}
// Today 18:00 · Tomorrow 02:30 · Fri 02:30 · Nov 20, 02:30
function nextTime(ms, now) {
  var d = new Date(ms), today = dayStart(new Date(now || Date.now()));
  if (ms < today + 86400000) return 'Today ' + hm(d);
  if (ms < today + 2 * 86400000) return 'Tomorrow ' + hm(d);
  if (ms < today + 7 * 86400000) return DAYS[d.getDay()] + ' ' + hm(d);
  return monthDay(d) + ', ' + hm(d);
}
// Today 12:00:04 · Yesterday 17:42:10 · Thu, Nov 12, 09:01:55 — a run's start.
function dayClock(ms, now) {
  var d = new Date(ms), today = dayStart(new Date(now || Date.now()));
  var t = hm(d) + ':' + pad(d.getSeconds());
  if (ms >= today) return 'Today ' + t;
  if (ms >= today - 86400000) return 'Yesterday ' + t;
  return DAYS[d.getDay()] + ', ' + monthDay(d) + ', ' + t;
}
// Fri, Nov 20, 02:30 — the schedule preview.
function dayTime(ms) { var d = new Date(ms); return DAYS[d.getDay()] + ', ' + monthDay(d) + ', ' + hm(d); }
// 0.6 s · 8.1 s · 42 s · 3 min 20 s · 1 h 5 min
function duration(ms) {
  if (ms == null || ms < 0) return '—';
  if (ms < 1000) return Math.round(ms) + ' ms';
  if (ms < 10000) return (ms / 1000).toFixed(1) + ' s';
  var s = Math.round(ms / 1000);
  if (s < 60) return s + ' s';
  if (s < 3600) return Math.floor(s / 60) + ' min' + (s % 60 ? ' ' + (s % 60) + ' s' : '');
  return Math.floor(s / 3600) + ' h' + (Math.floor(s / 60) % 60 ? ' ' + (Math.floor(s / 60) % 60) + ' min' : '');
}

// ---------------------------------------------------------------- status chips

// Status is a pill with one of the five dots and its word, never colour
// alone (DESIGN.md §X.14). The stored value stays "cancelled"; the page says
// "Canceled" (American English).
var STATUS = {
  ok: ['OK', 'ok'], failed: ['Failed', 'bad'], running: ['Running', 'run'], queued: ['Queued', 'wait'],
  skipped: ['Skipped', 'off'], cancelled: ['Canceled', 'off'], pending: ['Pending', 'wait']
};
function chip(status) {
  var s = STATUS[status] || [status || '?', 'wait'];
  return h('span', { class: 'nb-pill au-st au-st-' + (STATUS[status] ? status : 'queued') },
    h('span', { class: 'nb-dot ' + s[1], 'aria-hidden': 'true' }), s[0]);
}

// ---------------------------------------------------------------- the details switch

// Show details (DESIGN.md §X.13) is the header's one switch for all of
// Newbound (app.ui keeps it, per browser, as body.nb-details). With it on the
// page shows its hints (.au-hint), and ⓘ buttons (which hold every technical name);
// popovers and drawers follow it, with no switch of their own. The page's old
// key goes, like the kit's old per-app keys.
var OLD_DETAILS_KEY = 'automations-showdetails';
function detailsOn() { return document.body.classList.contains('nb-details'); }
// an ⓘ (the kit's): {name, text, details: [{title, value}]}; null before app.ui
function info(o) { return UI && UI.infoButton ? UI.infoButton(o) : null; }

// ---------------------------------------------------------------- shared state

var STATE = {
  catalog: null,      // automations.catalog
  list: null,         // automations.list (+ description)
  vault: null,        // vault.list
  servers: null,      // mcp.servers
  route: { tab: 'automations' }
};
function loadCatalog(cb) {
  call('automations', 'catalog', {}, function(r) {
    var e = fail(r);
    STATE.catalogErr = e || null;
    if (!e) STATE.catalog = r.data;
    if (cb) cb();
  });
}

// ---------------------------------------------------------------- routing

// #  #new (start screen)  #new/<draft|full|r-recipe|starter>  #edit/<id>  #runs  #runs/<run id>  #credentials  #connections
var TABS = ['automations', 'runs', 'credentials', 'connections'];
function parseHash() {
  var raw = location.hash.replace(/^#/, '');
  var r = { tab: 'automations' };
  // the kit's addresses (DESIGN.md §X.15): #tab=runs, #q=backup (the page's
  // own search, filled in), #automation=<id>, #help
  if (/=/.test(raw) || raw === 'help') {
    var q = {};
    raw.split('&').forEach(function(kv) { var i = kv.indexOf('='); if (i < 0) q[decodeURIComponent(kv)] = true; else q[decodeURIComponent(kv.slice(0, i))] = decodeURIComponent(kv.slice(i + 1).replace(/\+/g, ' ')); });
    if (q.tab === 'all') q.tab = 'automations';
    if (TABS.indexOf(q.tab) !== -1) r.tab = q.tab;
    if (q.automation) { r.tab = 'automations'; r.view = 'edit'; r.id = q.automation; }
    if (typeof q.q === 'string') r.q = q.q;
    if (q.help) r.help = true;
    return r;
  }
  var p = raw.split('/');
  if (p[0] === 'new') { if (p[1]) { r.view = 'edit'; r.starter = p[1]; } else r.view = 'start'; }
  else if (p[0] === 'edit' && p[1]) { r.view = 'edit'; r.id = p[1]; }
  else if (TABS.indexOf(p[0]) !== -1) { r.tab = p[0]; if (p[0] === 'runs' && p[1]) r.run = p[1]; }
  return r;
}
function go(hash) { if (location.hash !== hash) location.hash = hash; else route(); }
var lastHash = null, ignoreHash = false;
// Leaving an editor with unsaved changes: a banner under the header (DESIGN.md
// §X.12, Alex's answer 6 A), never a pop-up. "Discard changes" is a danger
// button: it throws work away.
var LEAVE = null;
function closeLeave() { if (LEAVE) { LEAVE.close(); LEAVE = null; } }
function askLeave(target) {
  closeLeave();
  var slot = ROOT.querySelector('.au-banners');
  LEAVE = UI.banner(slot, { text: (EDIT.rec.name || 'This automation') + ' has unsaved changes.', actions: [
    { label: 'Keep editing', kind: 'quiet', onClick: function() { closeLeave(); var n = ROOT.querySelector('.au-ename'); if (n) n.focus(); } },
    { label: 'Discard changes', kind: 'danger', onClick: function() { closeLeave(); if (EDIT) EDIT.discard(); go(target || '#'); } }] });
  var k = LEAVE.el.querySelector('button');
  if (k) k.focus();
}
function onHash() {
  if (ignoreHash) { ignoreHash = false; return; }
  var next = parseHash();
  if (next.help && !next.view && !next.id) { openHelp(); return; }
  if (EDIT && EDIT.dirty() && !(next.view === 'edit' && (next.id || null) === (EDIT.routeId || null))) {
    var back = lastHash;
    var target = location.hash;
    ignoreHash = true;
    location.hash = back || '';
    headerFor(STATE.route);
    askLeave(target);
    return;
  }
  route();
}
function route() {
  lastHash = location.hash;
  closeLeave();
  var r = STATE.route = parseHash();
  if (r.help) {   // #help on load: the help panel over the All tab
    r = STATE.route = { tab: 'automations' };
    setTimeout(openHelp, 0);
  }
  ROOT.querySelectorAll('.tab-content').forEach(function(t) { t.classList.toggle('selected', t.classList.contains('au-tab-' + r.tab)); });
  closeRunPanel(true);
  headerFor(r);
  if (r.q != null) FIND[r.tab === 'runs' ? 'runs' : 'automations'] = r.q;
  if (r.tab === 'automations') {
    if (r.view === 'edit') openEditor(r);
    else if (r.view === 'start') { EDIT = null; ensureCatalog(function() { ensureVault(function() { ensureServers(function() { if (STATE.route.view === 'start') renderStart(tabView('automations'), false); }); }); }); }
    else { EDIT = null; showList(); }
  }
  else EDIT = null;
  if (r.tab === 'runs') showRuns(r);
  if (r.tab === 'credentials') showCredentials();
  if (r.tab === 'connections') showConnections();
}

// ---------------------------------------------------------------- the header

// app:header (DESIGN.md §X.2). The tabs are All · Runs · Credentials ·
// Connections; an opened automation replaces them with its name
// (⌂ Automations ▸ Daily backup), and "Automations" leads back. The one page
// action changes with the view: New automation (All), Add credential, Add
// server, none on Runs, Save in the editor.
var ICONS = '../app/asset/app/icons/ui/dark/';
var TAB_ID = { automations: 'all', runs: 'runs', credentials: 'credentials', connections: 'connections' };
function hdrEl() { return ROOT.querySelector('.au-hdr'); }
function hdrApi() { var e = hdrEl(); return e && e.api && e.api.setPath ? e.api : null; }
var ACTION = null;  // {label, icon, run}
// The page action is the kit's (app:header's setAction, §X.10): it never looks
// disabled; Save with blanks left marks them instead (markBlanks). The header
// is told only when the words or the icon change, so a redraw of the editor
// doesn't end "Saving…".
function setAction(o) {
  var api = hdrApi(), was = ACTION;
  ACTION = o;
  if (!api) return;
  if (o && was && was.label === o.label && was.icon === o.icon) return;
  var b = hdrEl().querySelector('.nb-hdr-action');
  if (b) { b.classList.remove('au-dirty'); b.removeAttribute('title'); }
  api.setAction(o ? { label: o.label, icon: ICONS + o.icon + '.svg' } : null);
}
function headerFor(r) {
  var api = hdrApi();
  if (!api) return;
  if (r.tab === 'automations' && (r.view === 'edit' || r.view === 'start')) {
    var name = r.view === 'start' ? 'New automation' : EDIT && EDIT.routeId === (r.id || null) ? EDIT.rec.name || 'Untitled automation' : r.id ? 'Automation' : 'New automation';
    setAction(r.view === 'edit' ? { label: 'Save', icon: 'save', run: function() { saveAutomation(false); } } : null);
    api.setPath([{ label: name }]);
    return;
  }
  setAction(r.tab === 'automations' ? { label: 'New automation', icon: 'add', run: function() { go('#new'); } }
    : r.tab === 'credentials' ? { label: 'Add credential', icon: 'add', run: function(b) { credDialog(null, null, b); } }
    : r.tab === 'connections' ? { label: 'Add server', icon: 'add', run: function() { serverDialog(null); } } : null);
  api.setPath([]);
  api.setActive(TAB_ID[r.tab]);
}
// the editor's name, as the header's last step, while it's typed
function headerName() {
  var api = hdrApi();
  if (api && EDIT && STATE.route.view === 'edit') api.setPath([{ label: EDIT.rec.name || 'Untitled automation' }]);
}
function hookHeader() {
  var host = hdrEl();
  host.addEventListener('nb-header-tab', function(e) {
    var id = e.detail && e.detail.id;
    go(id === 'all' ? '#' : '#' + id);
  });
  host.addEventListener('nb-header-title', function() { go('#'); });
  host.addEventListener('nb-header-action', function() {
    if (ACTION && ACTION.run) ACTION.run(host.querySelector('.nb-hdr-action'));
  });
  // ? opens Automations' help on the right (#help), like Applications'
  host.addEventListener('click', function(e) {
    var a = e.target.closest && e.target.closest('.nb-hdr a[aria-label="Help"]');
    if (!a) return;
    e.preventDefault();
    if (HELP) HELP.close(); else openHelp();
  });
}
// Help (?): the guide will show here, inside Newbound and offline (§X.13).
// Until each app's guide ships with its library, the panel says so.
var HELP = null;
function openHelp() {
  if (HELP || !UI) return;
  var body = h('p', null, 'Product and technical documentation will show here. It’s a work in progress.');
  var d = UI.drawer({ title: 'Automations help', body: body, from: ROOT.querySelector('.nb-hdr a[aria-label="Help"]'), onClose: function() {
    if (HELP === d) HELP = null;
    if (location.hash === '#help') { history.replaceState(null, '', location.pathname + location.search); lastHash = ''; }
  } });
  if (!d) return;
  PANEL = null;
  HELP = d;
  if (location.hash !== '#help' && !STATE.route.view) { history.replaceState(null, '', location.pathname + location.search + '#help'); }
}
function tabView(tab) { return ROOT.querySelector('.au-tab-' + tab + ' .au-view'); }

// A page heading (DESIGN.md §X.5): 20/500 with its count badge, then one
// line saying what the page is for, always shown. find: the page's own name
// search at the heading's right (Alex's answer 7 B, `/` goes there).
// extra sits after the count (the Credentials key store).
var FIND = { automations: '', runs: '' };
function sectionHead(title, count, desc, find, extra) {
  var ph = h('div', { class: 'nb-ph au-ph' },
    h('div', { class: 'au-ph-t' }, h('h2', null, title),
      count == null ? null : h('span', { class: 'nb-count au-count', 'aria-label': count + ' ' + title.toLowerCase() }, String(count)), extra || null),
    desc ? h('p', null, desc) : null);
  var top = h('div', { class: 'nb-pagetop au-head' }, ph);
  if (find && UI && UI.pagefind) {
    var pf = UI.pagefind(top, { placeholder: find.placeholder, value: FIND[find.key] || '', onInput: function(v) {
      FIND[find.key] = v;
      find.onInput(v);
    } });
    top.pagefind = pf;
  }
  return top;
}
function matches(name, q) { q = String(q || '').trim().toLowerCase(); return !q || String(name || '').toLowerCase().indexOf(q) !== -1; }

// Row keyboard: Enter or Space opens, like Security's rows.
function rowKeys(row, open) {
  // a click on a row's ⓘ opens the ⓘ, not the row
  row.addEventListener('click', function(e) { if (e.target.closest && e.target.closest('.nb-info')) return; open(e); });
  row.addEventListener('keydown', function(e) {
    if (e.target !== row) return;
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); open(e); }
  });
}

// ---------------------------------------------------------------- menus

// A row's ⋯ menu: the kit's (ui.rowMenu, DESIGN.md §X.12): at the button's
// end, a sheet on phones, ↑ ↓ move, Enter picks, Escape closes and goes back
// to the button. Items: {label, run, danger, disabled}; a disabled one isn't
// shown, '-' separators are the kit's spacing.
var MENU = null;
function closeMenu() {}
function openMenu(button, items) {
  UI.rowMenu(button, items.filter(function(it) { return it !== '-' && !it.disabled; })
    .map(function(it) { return { label: it.label, danger: !!it.danger, onClick: it.run }; }));
}

// ---------------------------------------------------------------- Automations tab

function loadList(cb) {
  var left = 2, list = null, descs = {}, err = null;
  function done() {
    if (--left) return;
    if (list) {
      list.forEach(function(a) { a.description = descs[a.id] || ''; });
      STATE.list = list;
    }
    if (cb) cb(err);
  }
  call('automations', 'list', {}, function(r) { err = fail(r); if (!err) list = r.data || []; done(); });
  call('automations', 'descriptions', {}, function(r) { if (!fail(r)) (r.data || []).forEach(function(d) { descs[d.id] = d.description; }); done(); });
}

function showList() {
  var view = tabView('automations');
  var wait = null;
  if (!STATE.list) { clear(view); wait = UI.loading(view, 'Loading automations…', { retry: showList }); }
  loadList(function(err) {
    if (wait) wait.done();
    if (STATE.route.tab !== 'automations' || STATE.route.view) return;
    if (err && !STATE.list) {
      clear(view);
      UI.state(view, { kind: 'error', text: 'Couldn’t load your automations.', help: 'Something went wrong on this device. Try again; if it keeps happening, the details help.',
        retry: showList, details: [{ title: 'Command', value: 'automations.list' }, { title: 'Answer', value: err }, { title: 'Time', value: UI.when(Date.now()) }] });
      return;
    }
    renderList();
  });
}

function renderList() {
  var view = clear(tabView('automations'));
  var list = STATE.list || [];
  if (!list.length) { renderEmpty(view); return; }
  var head = sectionHead('All automations', list.length, 'Steps that run on this machine or your other machines when something happens.',
    { key: 'automations', placeholder: 'Search automations', onInput: function() { fillList(); } });
  add(view, head);
  var body = h('div', { class: 'au-listbody' });
  add(view, body);
  function fillList() {
    clear(body);
    var q = FIND.automations;
    var shown = list.filter(function(a) { return matches(a.name || 'Untitled automation', q); });
    if (!shown.length) {
      UI.state(body, { kind: 'nomatch', text: 'No automations match “' + q.trim() + '”.', action: { label: 'Clear search', onClick: function() { if (head.pagefind) head.pagefind.clear(true); } } });
      return;
    }
    var table = h('div', { class: 'au-table au-alist', role: 'table', 'aria-label': 'Automations' },
      h('div', { class: 'au-thead', role: 'row' },
        h('span', { role: 'columnheader' }, 'Name'), h('span', { role: 'columnheader' }, 'Trigger'),
        h('span', { role: 'columnheader' }, 'Last run'), h('span', { role: 'columnheader', class: 'au-c-next' }, 'Next run'),
        h('span', { role: 'columnheader', class: 'au-c-on' }, 'Active', info({ name: 'Active', text: 'While it’s active, its trigger starts it. Run works either way.', details: [{ title: 'Saved as', value: 'enabled' }] })),
        h('span', { role: 'columnheader', 'aria-label': 'More' })));
    var now = Date.now();
    shown.slice().sort(function(a, b) { return String(a.name).toLowerCase() < String(b.name).toLowerCase() ? -1 : 1; })
      .forEach(function(a) { add(table, listRow(a, now)); });
    add(body, table);
  }
  fillList();
}

// A row's Run or Duplicate that failed says why on the row, under its name,
// until it's tried again.
var ROWERR = {};
function rowFailed(a, anchor, text) {
  ROWERR[a.id] = text;
  var old = anchor && document.contains(anchor) ? anchor.closest('.au-row') : null;
  if (!old) { showList(); return; }
  var row = listRow(a, Date.now());
  old.replaceWith(row);
  var more = row.querySelector('.au-more');
  if (more) more.focus();
}
function listRow(a, now) {
  var lr = a.last_run;
  var last;
  if (!lr) last = h('div', { class: 'au-cell au-c-last au-none' }, 'Never run');
  else {
    var when = lr.status === 'running' ? null : lr.finished;
    last = h('div', { class: 'au-cell au-c-last' }, chip(lr.status),
      when ? h('span', { class: 'au-when', title: absTime(when) }, relTime(when, now)) : null);
  }
  var next;
  if (!a.enabled) next = h('div', { class: 'au-cell au-c-next au-none' }, 'Off');
  else if (a.next_run) next = h('div', { class: 'au-cell au-c-next au-dim', title: absTime(a.next_run) }, nextTime(a.next_run, now));
  else next = h('div', { class: 'au-cell au-c-next au-none' }, '—');
  var row;
  var more = iconBtn('more', 'More: ' + a.name, function(e) {
    e.stopPropagation();
    openMenu(more, [
      { label: needsExample(a.trigger_kind) ? 'Run…' : 'Run', run: function() { runFromList(a, more); } },
      { label: 'Edit', run: function() { go('#edit/' + a.id); } },
      { label: 'Duplicate', run: function() { duplicate(a.id, function(e) { rowFailed(a, more, 'Couldn’t duplicate it: ' + e); }); } },
      { label: 'Delete automation…', danger: true, run: function() { removeAutomation(a, null, row, more); } }
    ]);
  }, 'au-more');
  more.setAttribute('aria-haspopup', 'menu');
  var sw = tgSwitch(a.enabled, a.name || 'Untitled automation', function() { setEnabled(a, this); }, 'au-onsw');
  row = h('div', { class: 'au-row', role: 'row', tabindex: '0', 'aria-label': a.name },
    h('div', { class: 'au-cell au-c-name' },
      nameKey('au-name', a.name || 'Untitled automation', a.id, null, 'Automation ID'),
      a.arm_error ? h('div', { class: 'au-sub au-ell au-errtext', title: a.arm_error }, a.arm_error)
        : a.sentence ? h('div', { class: 'au-sub au-ell au-say', title: a.sentence }, a.sentence)
        : a.description ? h('div', { class: 'au-sub au-ell', title: a.description }, a.description) : null,
      ROWERR[a.id] ? h('p', { class: 'au-rowerr', role: 'alert' }, ROWERR[a.id]) : null),
    h('div', { class: 'au-cell au-c-trig au-trig au-ell', title: a.trigger }, a.trigger),
    last, next,
    h('div', { class: 'au-cell au-c-on' }, sw),
    more);
  rowKeys(row, function() { go('#edit/' + a.id); });
  return row;
}

// The Active switch acts at once (§X.11): if saving fails it flips back and
// says why under it.
function setEnabled(a, input) {
  var on = input.checked;
  input.disabled = true;
  var cell = input.parentNode, old = cell && cell.querySelector('.nb-sw-err');
  if (old) old.remove();
  call('automations', 'set_enabled', { id: a.id, enabled: on }, function(r) {
    input.disabled = false;
    var e = fail(r);
    if (e) {
      input.checked = !on;
      if (cell) add(cell, h('p', { class: 'nb-sw-err', role: 'alert' }, e));
      return;
    }
    showList();
  });
}

// Run from the list (AUT-1 D1, D2): webhook and event automations ask for
// an example message first, filled in from the last run with that trigger;
// steps that change something get the heads-up first (R3). The run starts in
// the background and alerts if it fails.
function needsExample(kind) { return kind === 'webhook' || kind === 'event'; }
function runFromList(a, anchor) {
  var go_ = function(rec) {
    if (!needsExample(a.trigger_kind)) {
      headsUp(anchor, rec, null, function() { runInBackground(a, null, anchor); });
      return;
    }
    lastTrigger(a.id, a.trigger_kind, function(example, from) {
      exampleDrawer({ kind: a.trigger_kind, example: example, from: from, name: a.name || 'Untitled automation', rec: rec, anchor: anchor,
        status: 'The steps run for real.', onRun: function(v) { runInBackground(a, v, anchor); } });
    });
  };
  call('automations', 'get', { id: a.id }, function(r) { go_(fail(r) ? null : r.data); });
}
function runInBackground(a, example, anchor) {
  delete ROWERR[a.id];
  call('automations', 'run', { id: a.id, example: example, until: null, watching: false }, function(r) {
    var e = fail(r);
    if (e) { rowFailed(a, anchor, 'Couldn’t start it: ' + e); return; }
    var run = r.data;
    toast((a.name || 'The automation') + ' started.', { action: 'View', onAction: function() { openRun(run.id); } });
    showList();
  });
}

// onErr(e): where the failure shows (the row in the list, or the editor's
// name row)
function duplicate(id, onErr) {
  delete ROWERR[id];
  call('automations', 'duplicate', { id: id }, function(r) {
    var e = fail(r);
    if (e) { onErr(e); return; }
    toast('Duplicated as ' + ((r.data && r.data.name) || 'a copy') + '.');
    if (STATE.route.view === 'edit') go('#edit/' + r.data.id); else showList();
  });
}

// An inline type-the-name confirm (DESIGN.md §X.12, bench §5.6), right after
// `after` (the row, or the editor's name row): what goes, then the kit's
// confirm. Cancel or Escape takes it away and puts focus back on `back`.
function inlineDelete(after, o) {
  var old = ROOT.querySelector('.au-cdel');
  if (old) old.remove();
  var b = h('button', { type: 'button', class: 'nb-btn danger' }, o.label);
  var box = h('div', { class: 'au-cdel', role: 'group', 'aria-label': o.label }, o.text ? h('p', { class: 'au-cdel-what' }, o.text) : null, b);
  after.insertAdjacentElement('afterend', box);
  UI.confirmDelete(b, { name: o.name, label: o.label, onDelete: function(done) { o.onDelete(done); } });
  new MutationObserver(function(m, obs) {
    if (b.nbConfirm) return;
    obs.disconnect();
    box.remove();
    if (o.back && document.contains(o.back)) o.back.focus();
  }).observe(box, { childList: true });
  return box;
}

function removeAutomation(a, after, anchor, back) {
  var name = a.name || 'Untitled automation';
  inlineDelete(anchor, { name: name, label: 'Delete automation', back: back,
    text: name + ' and its run history are deleted. This can’t be undone.',
    onDelete: function(done) {
      call('automations', 'delete', { id: a.id, delete_runs: true }, function(r) {
        var e = fail(r);
        if (e) { done(e); return; }
        done();
        toast(name + ' deleted.');
        if (after) after(); else showList();
      });
    } });
}

// ---------------------------------------------------------------- empty state

function renderEmpty(view) {
  renderStart(view, true);
}

// Starters open the editor prefilled (nothing is saved until Save).
var STARTERS = [
  { id: 'nightly', icon: 'term', title: 'Run a script every night', meta: 'Schedule · Script', make: function() {
    return { name: 'Nightly script', description: '', enabled: true,
      trigger: { kind: 'schedule', every: { n: 1, unit: 'days' }, at: '02:00' },
      steps: [{ id: 's1', name: 'Run the script', kind: 'script', peer: null, when: null, continue_on_error: false, retries: 0, timeout_secs: 600,
        params: { shell: '', script: '', cwd: '', env: {} } }] };
  } },
  { id: 'webhook', icon: 'link', title: 'Post to a chat when a webhook is called', meta: 'Webhook · HTTP request', make: function() {
    return { name: 'Post to a chat', description: '', enabled: true, trigger: { kind: 'webhook' },
      steps: [{ id: 's1', name: 'Post to the chat', kind: 'http', peer: null, when: null, continue_on_error: false, retries: 0, timeout_secs: 30,
        params: { method: 'POST', url: '', headers: {}, query: {}, json: { text: '{{trigger.body.text}}' } } }] };
  } },
  { id: 'disks', icon: 'peer', title: 'Check disk space on all my machines', meta: 'Schedule · Script on each machine', perMachine: true, make: function(os) {
    // os: each machine's OS ('' = this machine), from scripts.shells; the default shell is sh on
    // Linux, macOS and the Pi, PowerShell on Windows, so the script follows the OS.
    os = os || {};
    return { name: 'Disk space check', description: '', enabled: true,
      trigger: { kind: 'schedule', every: { n: 6, unit: 'hours' } },
      steps: starterMachines().map(function(m, i) {
        var win = os[m.id || ''] === 'windows';
        return { id: 's' + (i + 1), name: 'Check ' + m.name, kind: 'script', peer: m.id, when: null, continue_on_error: true, retries: 0, timeout_secs: 60,
          params: { shell: '', script: win ? DF_WINDOWS : 'df -h /', cwd: '', env: {} } };
      }) };
  } }
];
var DF_WINDOWS = "Get-PSDrive -PSProvider FileSystem | Where-Object Used | Format-Table Name, @{n='Used GB';e={[math]::Round($_.Used/1GB,1)}}, @{n='Free GB';e={[math]::Round($_.Free/1GB,1)}} -AutoSize";
function starterMachines() {
  return [{ id: null, name: 'this machine' }].concat(((STATE.catalog && STATE.catalog.peers) || []).map(function(p) { return { id: p.id || p.uuid, name: p.name || p.id || p.uuid }; }));
}
// Each machine's OS, through its scripts.shells (kept for the script form); a machine that
// doesn't answer counts as not Windows.
function machineOS(cb) {
  var ms = starterMachines(), os = {}, left = ms.length;
  ms.forEach(function(m) {
    var k = m.id || '';
    call('scripts', 'shells', {}, function(r) {
      if (!fail(r)) { os[k] = r.os; if (!SHELLS[k] || SHELLS[k].loading) SHELLS[k] = r; }
      if (!--left) cb(os);
    }, m.id || null);
  });
}

// ---------------------------------------------------------------- editor

var EDIT = null;
var KIND = {
  command: { label: 'Command', icon: 'cmd', desc: 'Run any Newbound command, a flow, or a connector.' },
  script: { label: 'Script', icon: 'term', desc: 'Run a shell or Python script on this or another machine.' },
  http: { label: 'HTTP request', icon: 'link', desc: 'Call a web address: GET, POST, JSON or a form.' },
  mcp: { label: 'MCP tool', icon: 'plug', desc: 'Call a tool on an MCP server from Connections.' },
  condition: { label: 'Condition', icon: 'branch', desc: 'Stop here unless something is true.' }
};
var TRIGGERS = [['manual', 'Manual'], ['schedule', 'Schedule'], ['event', 'Event'], ['webhook', 'Webhook']];

// The record without what forms add as empty defaults (null, "", {}), with
// sorted keys: what "unsaved changes" compares.
function canon(v) {
  function c(x) {
    if (Array.isArray(x)) return x.map(c);
    if (x && typeof x === 'object') {
      var o = {};
      Object.keys(x).sort().forEach(function(k) {
        var y = c(x[k]);
        if (y === null || y === '' || y === undefined || (y && typeof y === 'object' && !Array.isArray(y) && !Object.keys(y).length)) return;
        o[k] = y;
      });
      return o;
    }
    return x;
  }
  return JSON.stringify(c(v));
}
function blankAutomation() {
  return { name: '', description: '', enabled: true, trigger: { kind: 'manual' }, concurrency: 'skip', timeout_secs: 3600, on_failure: null, steps: [] };
}
function ensureVault(cb) {
  if (STATE.vault) { cb(); return; }
  call('vault', 'list', {}, function(r) { if (!fail(r)) STATE.vault = r; cb(); });
}
function ensureServers(cb) {
  if (STATE.servers) { cb(); return; }
  call('mcp', 'servers', {}, function(r) { if (!fail(r)) STATE.servers = r.servers || []; cb(); });
}
function ensureList(cb) { if (STATE.list) cb(); else loadList(function() { cb(); }); }

function openEditor(r) {
  var view = tabView('automations');
  if (EDIT && r.id && EDIT.routeId === r.id) { renderEditor(); return; }
  clear(view);
  var wait = UI.loading(view, 'Loading the automation…');
  var left = 3;
  var rec = null, err = null, extra = null;
  function done() {
    if (--left) return;
    wait.done();
    if (STATE.route.view !== 'edit') return;
    if (err) {
      clear(view);
      UI.state(view, { kind: 'error', text: 'Couldn’t open this automation.', help: 'It may have been deleted. "Automations" in the header goes back to the list.',
        retry: function() { openEditor(r); }, details: [{ title: 'Command', value: 'automations.get' }, { title: 'Answer', value: err }, { title: 'Automation ID', value: r.id || '' }] });
      return;
    }
    startEditor(rec, r.id || null, !r.id && !!r.starter, extra);
  }
  ensureVault(function() { ensureServers(function() { ensureList(done); }); });
  ensureCatalog(done);
  if (r.id) call('automations', 'get', { id: r.id }, function(res) { err = fail(res); if (!err) rec = res.data; done(); });
  else {
    // A starter is built once the catalog (the peers) has loaded; the per-machine one also asks
    // each machine for its OS.
    ensureCatalog(function() {
      var sk = r.starter || '';
      if (sk === 'draft' && STATE.draft) { rec = STATE.draft.rec; extra = { mode: 'simple' }; STATE.draft = null; done(); return; }
      var def = /^r-/.test(sk) ? recipeById(sk.slice(2)) : null;
      if (def) {
        var vals = def.values(), out = def.build(vals);
        rec = out.rec;
        extra = { mode: 'simple', recipe: { def: def, values: vals, open: null, autoName: out.rec.name, companion: out.companion || null } };
        done(); return;
      }
      var st = STARTERS.filter(function(x) { return x.id === sk; })[0];
      if (!st) { rec = blankAutomation(); extra = { mode: 'full' }; done(); }
      else if (st.perMachine) machineOS(function(os) { rec = st.make(os); done(); });
      else { rec = st.make(); done(); }
    });
  }
}
function ensureCatalog(cb) { if (STATE.catalog) cb(); else loadCatalog(cb); }
// What the editor and the starters pick from (triggers, steps, machines)
// didn't load: the error state where they are, with Try again (§X.19).
function catalogNote(into, again) {
  if (!STATE.catalogErr || STATE.catalog) return;
  var box = h('div', { class: 'au-catalog-err' });
  add(into, box);
  UI.state(box, { kind: 'error', text: 'Couldn’t load the triggers, steps and machines to pick from.',
    help: 'Their lists stay empty until they load.', retry: function() { loadCatalog(again); },
    details: [{ title: 'Command', value: 'automations.catalog' }, { title: 'Answer', value: STATE.catalogErr }, { title: 'Time', value: UI.when(Date.now()) }] });
}

function startEditor(rec, id, prefilled, extra) {
  rec = Object.assign(blankAutomation(), rec);
  rec.steps = (rec.steps || []).map(function(s) { return Object.assign({ peer: null, when: null, continue_on_error: false, retries: 0, timeout_secs: 300, params: {} }, s); });
  EDIT = {
    rec: rec, routeId: id, saved: prefilled ? null : canon(rec), open: {}, opts: {}, autoOpts: false,
    problems: [], token: null, lastRun: null, preview: null, previewErr: null, trigCache: {},
    mode: (extra && extra.mode) || readView(id) || 'full', recipe: (extra && extra.recipe) || null, sentence: null, tries: {}, rawView: {},
    dirty: function() { return canon(EDIT.rec) !== EDIT.saved; },
    discard: function() { EDIT = null; }
  };
  EDIT.savedRec = prefilled ? null : deep(rec);
  // A new automation opens its first step (in the full view); a saved one opens collapsed.
  if (!id && rec.steps[0] && EDIT.mode !== 'simple') EDIT.open[rec.steps[0].id] = true;
  if (EDIT.recipe) EDIT.recipe.open = nextOpen(null);
  renderEditor();
  refreshSentence();
  if (id) loadLastRun(id);
  previewSchedule();
  if (!id && !EDIT.recipe) { var n = ROOT.querySelector('.au-ename'); if (n) n.focus(); }
  else if (EDIT.recipe) { var b0 = ROOT.querySelector('.au-blankpanel input, .au-blankpanel select, .au-blankpanel textarea, .au-blankpanel button'); if (b0) b0.focus(); }
}
function loadLastRun(id) {
  call('runs', 'list', { automation: id, status: null, limit: 1, before: null }, function(r) {
    if (fail(r) || !r.data || !r.data.length) return;
    call('runs', 'get', { run: r.data[0].id }, function(g) { if (!fail(g) && EDIT && EDIT.routeId === id) EDIT.lastRun = g.data; });
  });
}

// Inputs write straight into EDIT.rec; only structural changes re-render.
// Save is the header's page action: a dot on it while there are changes.
function changed() {
  if (!EDIT) return;
  refreshSentence();
  var host = hdrEl(), save = host && host.querySelector('.nb-hdr-action');
  if (save && STATE.route.view === 'edit') {
    var d = EDIT.dirty();
    save.classList.toggle('au-dirty', d);
    save.title = d ? 'Save: unsaved changes' : 'Save';
  }
  if (EDIT.shownName !== EDIT.rec.name) { EDIT.shownName = EDIT.rec.name; debounce('hname', headerName, 150); }
}
// Duplicate or Run from the editor that failed: one line under the name row,
// until the next try (null clears it).
function editorError(text) {
  if (!EDIT) return;
  EDIT.actErr = text || null;
  var old = ROOT.querySelector('.au-acterr');
  if (old) old.remove();
  var bar = ROOT.querySelector('.au-ebar');
  if (text && bar) bar.insertAdjacentElement('afterend', h('p', { class: 'au-err au-acterr', role: 'alert' }, text));
}
function renderEditor() {
  if (!EDIT) return;
  var view = tabView('automations');
  var scroller = ROOT.querySelector('.au-scroll'), top = scroller.scrollTop;
  var focusKey = document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.f : null;
  clear(view);
  var rec = EDIT.rec;
  var ed = h('div', { class: 'au-editor' });
  // the name row: the name (the page's heading), its ⓘ, and ⋯ with
  // Duplicate and Delete (Alex's answer 3 B); then Active and Run. Save is
  // the header's page action; "Automations" in the header leads back.
  var name = h('input', { class: 'au-ename', value: rec.name, placeholder: 'Untitled automation', 'aria-label': 'Automation name', dataset: { f: 'name' },
    on: { input: function() { rec.name = name.value; changed(); } } });
  var nameRow;
  var more = iconBtn('more', 'More', function(e) {
    e.stopPropagation();
    openMenu(more, [
      { label: 'Duplicate', disabled: !EDIT.routeId, run: function() { editorError(null); duplicate(EDIT.routeId, function(e) { editorError('Couldn’t duplicate it: ' + e); }); } },
      { label: 'Delete automation…', danger: true, disabled: !EDIT.routeId, run: function() {
        removeAutomation({ id: EDIT.routeId, name: rec.name }, function() { EDIT = null; go('#'); }, nameRow, more);
      } }
    ]);
  }, 'au-emore');
  more.setAttribute('aria-haspopup', 'menu');
  var idInfo = rec.id ? info({ name: rec.name || 'This automation', text: 'Its ID names it in the store, in webhook addresses and in the runs.',
    details: [{ title: 'Automation ID', value: rec.id }].concat(rec.owner ? [{ title: 'Owner', value: rec.owner }] : []) }) : null;
  setAction({ label: 'Save', icon: 'save', run: function() { saveAutomation(false); } });
  nameRow = h('div', { class: 'au-ebar' },
    h('div', { class: 'au-ebar-name' }, name, idInfo, more),
    h('div', { class: 'au-ebar-r' },
      swButton(rec.enabled, 'Active', function() { rec.enabled = this.checked; changed(); }, { words: 'Active', dataset: { f: 'enabled' } }),
      key('enabled', 'Active'),
      btn(needsExample((rec.trigger || {}).kind) ? 'Run…' : 'Run', 'au-outline au-runbtn', function() { if (recipeState() && blanksLeft()) { markBlanks(true); return; } runFromEditor(this); }, 'play')));
  add(ed, nameRow);
  if (EDIT.actErr) add(ed, h('p', { class: 'au-err au-acterr', role: 'alert' }, EDIT.actErr));
  catalogNote(ed, function() { renderEditor(); });
  // problems from save
  if (EDIT.problems.length) add(ed, problemsBox());
  if (EDIT.mode === 'simple') renderSimple(ed);
  else {
    add(ed, sentenceCard());
    // When
    add(ed, h('div', { class: 'au-sec-lbl nb-mlabel' }, 'When', info({ name: 'When', text: 'What starts it.', details: [{ title: 'Saved as', value: 'trigger.kind = ' + ((rec.trigger || {}).kind || 'manual') }] })), triggerCard());
    // Then
    add(ed, h('div', { class: 'au-sec-lbl nb-mlabel au-then' }, 'Then', info({ name: 'Steps', text: 'They run in order. A failed step stops the rest, unless it may fail.', details: [{ title: 'Saved as', value: 'steps (' + (rec.steps || []).length + ')' }] })), stepsBlock());
    add(ed, automationOptions());
    add(ed, h('div', { class: 'au-viewlink' }, h('button', { type: 'button', class: 'au-link', on: { click: function() { setMode('simple'); } } }, 'Simple view')));
  }
  add(view, ed);
  var rn = view.querySelector('.au-recipe-card .au-next');
  if (rn) fillPreview(rn);
  changed();
  markBlanks(false);
  scroller.scrollTop = top;
  if (focusKey) { var f = view.querySelector('[data-f="' + focusKey + '"]'); if (f) f.focus(); }
}

// ---------------------------------------------------------------- save

// What went wrong saving, in the editor's problems box (focused); `then` is
// what to do after fixing them: save (Save) or run it (Run saves first).
function showProblems(list) {
  EDIT.problems = list;
  renderEditor();
  var box = ROOT.querySelector('.au-problems');
  if (box) { box.scrollIntoView({ block: 'nearest' }); box.focus(); }
}
function saveAutomation(regen, cb, then) {
  if (EDIT) EDIT.then = then || 'save';
  var R = recipeState();
  if (R) {
    if (blanksLeft()) { markBlanks(true); if (cb) cb(false); return; }
    if (R.companion && !R.companionId) {
      call('automations', 'save', { automation: deep(R.companion), regenerate_token: false }, function(r) {
        var e = fail(r);
        if (e) { showProblems(['Couldn’t save the failure message: ' + e]); if (cb) cb(false); return; }
        R.companionId = r.data.id;
        EDIT.rec.on_failure = r.data.id;
        saveAutomation(regen, cb);
      });
      return;
    }
  }
  // Saving after the "this tool changed" banner accepts the tool as it is now.
  if (EDIT.newFp) EDIT.rec.steps.forEach(function(s) { if (s.kind === 'mcp' && EDIT.newFp[s.id]) s.params.fingerprint = EDIT.newFp[s.id]; });
  EDIT.newFp = null;
  var rec = deep(EDIT.rec);
  var api = hdrApi();
  if (api) api.setBusy('Saving…');
  call('automations', 'save', { automation: rec, regenerate_token: !!regen }, function(r) {
    if (api) api.setBusy(false);
    var e = fail(r);
    if (e) {
      showProblems((r && (r.problems || (r.data && r.data.problems))) || [e]);
      if (cb) cb(false);
      return;
    }
    var wasNew = !EDIT.routeId;
    EDIT.problems = [];
    EDIT.actErr = null;
    EDIT.rec = Object.assign(blankAutomation(), r.data);
    EDIT.saved = canon(EDIT.rec);
    EDIT.savedRec = deep(EDIT.rec);
    EDIT.routeId = r.data.id;
    EDIT.recipe = null;
    writeView(EDIT.routeId, EDIT.mode);
    if (r.token) EDIT.token = r.token;   // shown once, never again
    STATE.list = null;
    if (wasNew) { history.replaceState(null, '', '#edit/' + r.data.id); lastHash = location.hash; STATE.route = parseHash(); }
    renderEditor();
    previewSchedule();
    refreshSentence();
    toast((EDIT.rec.name || 'The automation') + ' saved.');
    if (cb) cb(true);
  });
}

// "Step 2 (s2) "Name": sentence" → {sid, msg}
function problemOf(p) {
  var m = /^Step (\d+) \(([^)]+)\)(?: "(?:[^"\\]|\\.)*")?: ([\s\S]*)$/.exec(p);
  return m ? { n: +m[1], sid: m[2], msg: m[3] } : { msg: p };
}
function stepProblems(sid) {
  return EDIT.problems.map(problemOf).filter(function(p) { return p.sid === sid; }).map(function(p) { return p.msg; });
}
function problemsBox() {
  var list = h('ul');
  EDIT.problems.forEach(function(p) {
    var q = problemOf(p);
    var step = q.sid ? EDIT.rec.steps.filter(function(s) { return s.id === q.sid; })[0] : null;
    if (step) {
      add(list, h('li', null, h('a', { href: '#', on: { click: function(e) {
        e.preventDefault();
        EDIT.open[step.id] = true;
        renderEditor();
        var card = ROOT.querySelector('[data-step="' + step.id + '"]');
        if (card) { card.scrollIntoView({ block: 'center' }); var n = card.querySelector('.au-sname'); if (n) n.focus(); }
      } } }, 'Step ' + q.n + ' · ' + (step.name || KIND[step.kind].label)), ': ' + q.msg));
    } else add(list, h('li', null, q.msg));
  });
  var n = EDIT.problems.length;
  return h('div', { class: 'au-problems', role: 'alert', tabindex: '-1' },
    h('div', { class: 'au-problems-t' }, (n === 1 ? '1 problem. Fix it, then ' : n + ' problems. Fix them, then ') + (EDIT.then === 'run' ? 'run it again.' : 'save again.')), list);
}

// ---------------------------------------------------------------- trigger

function seg(options, value, label, onpick, cls) {
  var s = h('div', { class: 'au-seg' + (cls ? ' ' + cls : ''), role: 'radiogroup', 'aria-label': label });
  options.forEach(function(o) {
    var b = h('button', { type: 'button', role: 'radio', 'aria-checked': o[0] === value ? 'true' : 'false', tabindex: o[0] === value ? '0' : '-1',
      on: { click: function() { onpick(o[0]); } } }, o[1]);
    add(s, b);
  });
  s.addEventListener('keydown', function(e) {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    var bs = [].slice.call(s.querySelectorAll('button')), i = bs.indexOf(document.activeElement);
    var j = (i + (e.key === 'ArrowRight' ? 1 : -1) + bs.length) % bs.length;
    e.preventDefault(); bs[j].click();
    var again = ROOT.querySelector('[aria-label="' + label + '"] [aria-checked="true"]'); if (again) again.focus();
  });
  return s;
}
function catalogTrigger(kind) { return ((STATE.catalog && STATE.catalog.triggers) || []).filter(function(t) { return t.kind === kind; })[0] || {}; }

function triggerCard() {
  var t = EDIT.rec.trigger || (EDIT.rec.trigger = { kind: 'manual' });
  var body = h('div', { class: 'au-card-body' });
  add(body, seg(TRIGGERS, t.kind, 'Trigger', function(kind) {
    if (kind === t.kind) return;
    EDIT.trigCache[t.kind] = t;
    var next = EDIT.trigCache[kind] || ({ schedule: { kind: 'schedule', every: { n: 1, unit: 'days' }, at: '02:00' }, event: { kind: 'event', app: '', event: '', match: {} } }[kind]) || { kind: kind };
    EDIT.rec.trigger = next;
    changed(); renderEditor(); previewSchedule();
  }, 'au-seg-trig'));
  var desc = catalogTrigger(t.kind).description;
  if (desc) add(body, h('div', { class: 'au-hint au-trig-hint' }, desc));
  if (t.kind === 'schedule') scheduleForm(body, t);
  else if (t.kind === 'event') eventForm(body, t);
  else if (t.kind === 'webhook') webhookForm(body, t);
  else add(body, h('p', { class: 'au-manual' }, 'Runs only when you press Run.'));
  return h('div', { class: 'au-card au-trigger' }, body);
}

function scheduleForm(body, t) {
  var useCron = t.cron != null && t.cron !== false;
  var row = h('div', { class: 'au-sched' });
  if (useCron) {
    add(row, h('span', null, 'Cron'), h('input', { class: 'au-in au-mono au-cron', value: t.cron || '', placeholder: '0 2 * * *', 'aria-label': 'Cron line (minute hour day month weekday)', dataset: { f: 'cron' },
      on: { input: function() { t.cron = this.value; changed(); previewSchedule(); } } }));
  } else {
    if (!t.every) t.every = { n: 1, unit: 'days' };
    var units = [['minutes', 'minutes'], ['hours', 'hours'], ['days', 'days'], ['weeks', 'weeks']];
    if (t.every.unit === 'seconds') units.unshift(['seconds', 'seconds']);
    var unit = h('select', { class: 'au-in au-u', 'aria-label': 'Unit', dataset: { f: 'unit' }, on: { change: function() {
      t.every.unit = this.value;
      if (this.value !== 'days' && this.value !== 'weeks') delete t.at;
      else if (!t.at) t.at = '02:00';
      changed(); renderEditor(); previewSchedule();
    } } }, units.map(function(u) { return h('option', { value: u[0], selected: t.every.unit === u[0] }, u[1]); }));
    add(row, h('span', null, 'Every'),
      h('input', { class: 'au-in au-n', type: 'number', min: '1', value: String(t.every.n || 1), 'aria-label': 'Every how many', dataset: { f: 'n' },
        on: { input: function() { var v = parseInt(this.value, 10); t.every.n = isNaN(v) ? this.value : v; changed(); previewSchedule(); } } }),
      unit,
      (t.every.unit === 'days' || t.every.unit === 'weeks') ? h('span', { class: 'au-at' }, 'at ',
        h('input', { class: 'au-in au-t', value: t.at || '', placeholder: 'HH:MM', 'aria-label': 'At (local time, HH:MM)', dataset: { f: 'at' },
          on: { input: function() { t.at = this.value; changed(); previewSchedule(); } } })) : null);
  }
  add(row, ckBox('Use cron', useCron, function() {
      if (this.checked) { t.cron = t.cron || '0 2 * * *'; } else { delete t.cron; if (!t.every) t.every = { n: 1, unit: 'days' }; }
      changed(); renderEditor(); previewSchedule();
    }, { k: 'cron', dataset: { f: 'usecron' } }));
  add(body, row);
  // the format's rule, always shown (DESIGN.md §X.11), not only in the placeholder
  if (useCron) add(body, h('p', { class: 'nb-help au-rule' }, 'Five fields: minute hour day month weekday.'));
  else if (t.every.unit === 'days' || t.every.unit === 'weeks') add(body, h('p', { class: 'nb-help au-rule' }, '24-hour time, like 02:30.'));
  var next = h('div', { class: 'au-next', 'aria-live': 'polite' });
  fillPreview(next);
  add(body, next);
}
function fillPreview(next) {
  clear(next);
  add(next, h('span', { class: 'au-nl' }, 'Next'));
  if (EDIT.previewErr) { add(next, h('span', { class: 'au-errtext' }, EDIT.previewErr)); return; }
  if (!EDIT.preview) { add(next, h('span', { class: 'au-v au-dim' }, '…')); return; }
  if (!EDIT.preview.length) { add(next, h('span', { class: 'au-v au-dim' }, 'Never within a year')); return; }
  EDIT.preview.forEach(function(ms, i) {
    if (i) add(next, h('span', { class: 'au-sep', 'aria-hidden': 'true' }, '·'));
    add(next, h('span', { class: 'au-v', title: absTime(ms) }, dayTime(ms)));
  });
}
// The preview comes from the engine (preview_schedule), so it can't disagree
// with the real schedule. Unsaved changes count from now, like a save would.
function previewSchedule() {
  if (!EDIT || !EDIT.rec.trigger || EDIT.rec.trigger.kind !== 'schedule') return;
  debounce('preview', function() {
    if (!EDIT) return;
    var t = EDIT.rec.trigger;
    var saved = EDIT.savedRec || null;
    var same = saved && JSON.stringify(saved.trigger) === JSON.stringify(t);
    call('automations', 'preview_schedule', { trigger: t, updated: same ? (saved.updated || null) : null, count: 3 }, function(r) {
      if (!EDIT) return;
      var e = fail(r);
      EDIT.previewErr = e;
      EDIT.preview = e ? null : (r.data.times || []);
      var next = ROOT.querySelector('.au-next');
      if (next) fillPreview(next);
    });
  }, 250);
}

function eventForm(body, t) {
  var events = (STATE.catalog && STATE.catalog.events) || [];
  var apps = [];
  events.forEach(function(e) { if (apps.indexOf(e.app) === -1) apps.push(e.app); });
  apps.sort();
  var custom = (t.app && apps.indexOf(t.app) === -1) || EDIT.customEvent;
  var grid = h('div', { class: 'au-grid2', style: 'margin-top:16px' });
  if (!custom) {
    var appSel = h('select', { class: 'au-in au-mono', id: 'au-ev-app', dataset: { f: 'evapp' }, on: { change: function() {
      if (this.value === '__other') { EDIT.customEvent = true; renderEditor(); return; }
      t.app = this.value; t.event = ''; changed(); renderEditor();
    } } }, h('option', { value: '', selected: !t.app }, 'Choose an app'),
      apps.map(function(a) { return h('option', { value: a, selected: a === t.app }, a); }), h('option', { value: '__other' }, 'Another app…'));
    var evs = events.filter(function(e) { return e.app === t.app; }).map(function(e) { return e.event; }).sort();
    var evSel = h('select', { class: 'au-in au-mono', id: 'au-ev-ev', disabled: !t.app, dataset: { f: 'evev' }, on: { change: function() { t.event = this.value; changed(); } } },
      h('option', { value: '', selected: !t.event }, t.app ? 'Choose an event' : 'Choose an app first'),
      evs.map(function(e) { return h('option', { value: e, selected: e === t.event }, e); }));
    add(grid, field('App', 'app', appSel, 'au-ev-app'), field('Event', 'event', evSel, 'au-ev-ev'));
  } else {
    add(grid,
      field('App', 'app', h('input', { class: 'au-in au-mono', id: 'au-ev-app', value: t.app || '', dataset: { f: 'evapp' }, on: { input: function() { t.app = this.value; changed(); } } }), 'au-ev-app'),
      field('Event', 'event', h('input', { class: 'au-in au-mono', id: 'au-ev-ev', value: t.event || '', dataset: { f: 'evev' }, on: { input: function() { t.event = this.value; changed(); } } }), 'au-ev-ev'));
  }
  add(body, grid);
  if (STATE.catalog && STATE.catalog.events_note) add(body, h('div', { class: 'au-hint' }, STATE.catalog.events_note));
  if (!t.match) t.match = {};
  var f = h('div', { class: 'au-field', style: 'margin-top:16px' }, h('div', { class: 'au-lbl' }, 'Only when', h('span', { class: 'au-lbl-opt' }, 'optional'), key('match', 'Only when')));
  add(f, kvRows(t.match, { keyLabel: 'Data field', valueLabel: 'equals', addLabel: 'Add a condition', typed: true, prefix: 'match' }));
  add(f, h('div', { class: 'au-hint' }, 'Runs only when every field of the event data equals its value.'));
  add(body, f);
}

function webhookForm(body, t) {
  var id = EDIT.rec.id;
  var url = id ? location.origin + '/automations/webhook?id=' + id : '';
  add(body, h('div', { class: 'au-field', style: 'margin-top:16px' },
    h('label', { class: 'au-lbl', for: 'au-wh-url' }, 'URL'),
    id ? h('div', { class: 'au-urlrow' }, h('input', { class: 'au-in au-mono', id: 'au-wh-url', readOnly: true, value: url }), copyBtn(function() { return url; }))
      : h('p', { class: 'au-dim au-small' }, 'Save the automation to get its URL and token.')));
  if (EDIT.token) {
    var tok = EDIT.token;
    add(body, h('div', { class: 'au-callout', role: 'status' },
      h('div', { class: 'au-callout-t' }, ic('key'), 'Copy this token now. It won’t be shown again.'),
      h('div', { class: 'au-urlrow' }, h('input', { class: 'au-in au-mono', readOnly: true, 'aria-label': 'Webhook token', value: tok }), copyBtn(function() { return tok; })),
      h('div', { class: 'au-callout-note' }, 'Send it in the header ', h('code', null, 'X-Automations-Token'), ', or add ', h('code', null, '&token=…'), ' to the URL for services that can only call a URL.')));
  } else if (id && t.has_token) {
    add(body, h('div', { class: 'au-hint' }, 'The token was shown once when it was made. Regenerate makes a new one; callers using the old one stop working.'));
  }
  add(body, h('div', { class: 'au-whrow' },
    ckBox('Also accept GET', !!t.allow_get, function() { t.allow_get = this.checked; changed(); }, { k: 'allow_get', dataset: { f: 'allowget' } }),
    id ? btn('Regenerate token', 'au-outline', function() {
      var b = this;
      UI.pop(b, { title: 'Regenerate the token?', body: 'Callers using the current token stop working until they use the new one.',
        foot: [{ label: 'Cancel', kind: 'secondary' }, { label: 'Regenerate token', kind: 'danger', onClick: function(close) { close(); saveAutomation(true); } }] });
    }, 'refresh') : null));
  add(body, h('div', { class: 'au-hint' }, 'GET is for services that can only open a URL; the token then travels in the URL.'));
  var host = location.hostname;
  var local = host === '127.0.0.1' || host === 'localhost' || host === '::1' || host === '[::1]';
  add(body, h('div', { class: 'au-note' }, ic('info'), h('span', null, local
    ? 'The caller has to be able to reach this machine. Newbound answers only on ' + host + ' here, so only programs on this computer can call this URL.'
    : 'The caller has to be able to reach this machine at ' + host + '.')));
}

function copyBtn(get) {
  return btn('Copy', 'au-outline', function() {
    var text = get();
    var done = function() { toast('Copied.'); };
    if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(text).then(done, function() { fallbackCopy(text); done(); });
    else { fallbackCopy(text); done(); }
  }, 'copy');
}
function fallbackCopy(text) {
  var ta = h('textarea', { style: 'position:fixed;left:-9999px;top:0' }); ta.value = text;
  document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); } catch (x) {}
  ta.remove();
}

// A labelled field: label text + its key (details switch) above the control.
// field(label, key, control, id, why, opt, rule): rule is a rule the value
// must follow, always shown under it and linked (DESIGN.md §X.11); why is
// help, shown with Show details.
function field(label, k, control, id, hintText, opt, rule) {
  // the label points at the form control itself, even inside a wrapper
  var first = Array.isArray(control) ? control[0] : control;
  var target = first && /^(INPUT|SELECT|TEXTAREA)$/.test(first.tagName) ? first : first && first.querySelector ? first.querySelector('input, select, textarea') : null;
  if (target && id && !target.id) target.id = id;
  return h('div', { class: 'au-field' },
    h('label', { class: 'au-lbl', for: target && target.id ? target.id : null }, label, opt ? h('span', { class: 'au-lbl-opt' }, opt) : null),
    control, rule ? ruleLine(target, rule) : null, detBlock(k, hintText));
}
var RULESEQ = 0;
function ruleLine(target, text) {
  var p = h('p', { class: 'nb-help au-rule', id: 'au-rule-' + (++RULESEQ) }, text);
  if (target) target.setAttribute('aria-describedby', ((target.getAttribute('aria-describedby') || '') + ' ' + p.id).trim());
  return p;
}

// Rows of name → value (env, headers, query, match). Values may hold templates.
function kvRows(obj, o) {
  var wrap = h('div', { class: 'au-kvs' });
  function redraw() { var n = kvRows(obj, o); wrap.replaceWith(n); }
  Object.keys(obj).forEach(function(k, i) {
    var v = obj[k];
    var shown = o.typed && typeof v !== 'string' ? JSON.stringify(v) : (v == null ? '' : String(v));
    var nameIn = h('input', { class: 'au-in au-mono', value: k, 'aria-label': o.keyLabel, dataset: { f: o.prefix + '-k-' + i } });
    nameIn.addEventListener('change', function() {
      var nk = nameIn.value.trim();
      UI.clearFieldError(nameIn);
      if (!nk || nk === k) { nameIn.value = k; return; }
      if (obj.hasOwnProperty(nk)) { nameIn.value = k; UI.fieldError(nameIn, 'There is already a ' + nk + '.', { after: nameIn.parentNode, focus: false }); return; }
      var copy = {}; Object.keys(obj).forEach(function(x) { copy[x === k ? nk : x] = obj[x]; });
      Object.keys(obj).forEach(function(x) { delete obj[x]; }); Object.assign(obj, copy);
      changed(); redraw();
    });
    var valIn;
    if (o.secretPick) {
      valIn = o.secretPick(obj, k);
    } else {
      valIn = h('input', { class: 'au-in' + (/\{\{/.test(shown) ? ' au-hastpl' : ''), value: shown, 'aria-label': (k || o.keyLabel) + ' ' + o.valueLabel, dataset: { f: o.prefix + '-v-' + i },
        on: { input: function() {
          var s = this.value;
          if (o.typed) { try { obj[k] = /^(true|false|null|-?\d+(\.\d+)?)$/.test(s.trim()) ? JSON.parse(s.trim()) : s; } catch (x) { obj[k] = s; } }
          else obj[k] = s;
          this.classList.toggle('au-hastpl', /\{\{/.test(s));
          changed();
        } } });
      if (o.templates !== false) valIn = tplWrap(valIn, o.sources);
    }
    add(wrap, h('div', { class: 'au-kv' }, nameIn, valIn,
      iconBtn('close', 'Remove ' + k, function() { delete obj[k]; changed(); redraw(); })));
  });
  add(wrap, h('button', { type: 'button', class: 'au-btn au-btn-sm au-kv-add', on: { click: function() {
    var base = o.newKey || 'NAME', k = base, n = 2;
    while (obj.hasOwnProperty(k)) k = base + '_' + n++;
    obj[k] = '';
    changed(); redraw();
    var rows = ROOT.querySelectorAll('[data-f^="' + o.prefix + '-k-"]'); if (rows.length) { rows[rows.length - 1].focus(); rows[rows.length - 1].select(); }
  } } }, ic('add'), o.addLabel));
  return wrap;
}

// ---------------------------------------------------------------- steps

function peerName(id) {
  if (!id) return 'this machine';
  var p = ((STATE.catalog && STATE.catalog.peers) || []).filter(function(x) { return x.id === id; })[0];
  return p ? (p.name || p.id) : id;
}
function newStepId() {
  var used = {}; (EDIT ? EDIT.rec.steps : []).forEach(function(s) { used[s.id] = true; });
  for (var i = 1; ; i++) if (!used['s' + i]) return 's' + i;
}
var STEP_NAMES = { command: 'Run a command', script: 'Run a script', http: 'Call a URL', mcp: 'Use a tool', condition: 'Only if' };
function newStep(kind) {
  var s = { id: newStepId(), name: STEP_NAMES[kind], kind: kind, peer: null, when: null, continue_on_error: false, retries: 0,
    timeout_secs: kind === 'script' ? 600 : kind === 'http' ? 30 : 300, params: {} };
  if (kind === 'command') s.params = { lib: '', ctl: '', cmd: '', params: {} };
  if (kind === 'script') s.params = { shell: '', script: '', cwd: '', env: {} };
  if (kind === 'http') s.params = { method: 'GET', url: '', headers: {}, query: {} };
  if (kind === 'mcp') s.params = { server: '', tool: '', args: {}, fingerprint: null };
  if (kind === 'condition') { s.when = ''; delete s.peer; }
  return s;
}

function stepsBlock() {
  var wrap = h('div', { class: 'au-steps' });
  var steps = EDIT.rec.steps;
  steps.forEach(function(s, i) {
    if (i) add(wrap, joinRow(i));
    add(wrap, stepCard(s, i));
  });
  if (steps.length) add(wrap, h('div', { class: 'au-join' }));
  if (recipeState()) return wrap;
  var addWrap = h('div', { class: 'au-addwrap' });
  var addBtn = h('button', { type: 'button', class: 'au-addstep', 'aria-haspopup': 'menu', 'aria-expanded': 'false',
    on: { click: function(e) { e.stopPropagation(); openAddMenu(addWrap, addBtn, steps.length); } } }, ic('add'), 'Add step');
  add(addWrap, addBtn);
  add(wrap, addWrap);
  if (!steps.length) add(wrap, h('p', { class: 'nb-help au-rule au-steps-empty' }, 'Steps run in order. A failed step stops the run unless it may fail.'));
  return wrap;
}
function joinRow(i) {
  var j = h('div', { class: 'au-join' });
  var b = h('button', { type: 'button', class: 'au-join-add', 'aria-haspopup': 'menu', 'aria-label': 'Add a step before step ' + (i + 1),
    on: { click: function(e) { e.stopPropagation(); openAddMenu(j, b, i); } } }, ic('add'), 'Add step');
  add(j, b);
  return j;
}

// The Add step menu: every kind with one line; one that can't be used here
// is disabled and says why.
var POP = null;
function closePop(refocus) {
  if (!POP) return;
  var p = POP; POP = null;
  p.el.remove();
  if (p.button) { p.button.setAttribute('aria-expanded', 'false'); if (refocus) p.button.focus(); }
  document.removeEventListener('mousedown', p.outside, true);
}
function openPop(anchorWrap, button, el, firstFocus) {
  closePop();
  anchorWrap.appendChild(el);
  var outside = function(e) { if (!el.contains(e.target) && e.target !== button && !button.contains(e.target)) closePop(); };
  POP = { el: el, button: button, outside: outside };
  button.setAttribute('aria-expanded', 'true');
  document.addEventListener('mousedown', outside, true);
  el.addEventListener('keydown', function(e) { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closePop(true); } });
  if (firstFocus) firstFocus.focus();
}
function kindAvailable(kind) {
  var c = ((STATE.catalog && STATE.catalog.steps) || []).filter(function(s) { return s.kind === kind; })[0];
  if (c && !c.available) return 'Not available on this instance.';
  if (kind === 'mcp' && !(STATE.servers || []).length) return 'mcp-none';
  return null;
}
function openAddMenu(anchorWrap, button, index) {
  var menu = h('div', { class: 'au-pop au-addmenu au-goalmenu', role: 'menu', 'aria-label': 'Add step' }, goalMenuBody(function(st) {
    closePop();
    st.id = newStepId();
    EDIT.rec.steps.splice(index, 0, st);
    EDIT.open[st.id] = true;
    changed(); renderEditor();
    var card = ROOT.querySelector('[data-step="' + st.id + '"] .au-sname'); if (card) { card.focus(); card.select(); }
  }));
  menu.style.top = (button.offsetTop + button.offsetHeight + 6) + 'px';
  if (button.classList.contains('au-join-add')) { menu.style.left = '0'; }
  else { menu.style.left = '50%'; menu.style.transform = 'translateX(-50%)'; }
  anchorWrap.classList.add('au-popanchor');
  openPop(anchorWrap, button, menu, menu.querySelector('[role="menuitem"]:not([aria-disabled])'));
}

function stepSummary(s) {
  var p = s.params || {};
  switch (s.kind) {
    case 'script': return (p.shell || 'default shell') + ' · ' + (String(p.script || '').split('\n').filter(function(l) { return l.trim(); })[0] || 'no script yet');
    case 'http': return (p.method || 'GET') + ' ' + (p.url || 'no URL yet');
    case 'command': return p.cmd ? p.lib + '.' + p.ctl + '.' + p.cmd : 'no command yet';
    case 'mcp': return p.tool ? serverName(p.server) + ' · ' + p.tool : 'no tool yet';
    case 'condition': return 'Continue only if ' + (s.when || '…');
  }
  return '';
}
function serverName(id) {
  var s = (STATE.servers || []).filter(function(x) { return x.id === id; })[0];
  return s ? s.name : (id || '?');
}

function stepCard(s, i) {
  var open = !!EDIT.open[s.id];
  var probs = stepProblems(s.id);
  var name = h('input', { class: 'au-sname', value: s.name || '', placeholder: KIND[s.kind].label, 'aria-label': 'Step ' + (i + 1) + ' name', dataset: { f: 'sname-' + s.id },
    on: { input: function() { s.name = this.value; changed(); } } });
  var chips = h('span', { class: 'au-schips' });
  if (s.kind !== 'condition' && s.peer) add(chips, h('span', { class: 'au-pchip', title: 'Runs on ' + peerName(s.peer) }, ic('peer'), peerName(s.peer)));
  var whenText = EDIT.mode === 'simple' && wholeTemplate(s.when) ? plainPath(wholeTemplate(s.when)) : s.when;
  if (s.kind !== 'condition' && s.when) add(chips, h('span', { class: 'au-pchip au-cchip', title: 'Only if ' + s.when }, ic('branch'), 'only if ' + whenText));
  var more = iconBtn('more', 'Step ' + (i + 1) + ' menu', function(e) {
    e.stopPropagation();
    var steps = EDIT.rec.steps;
    openMenu(more, [
      { label: 'Move up', icon: 'up', disabled: i === 0, run: function() { steps.splice(i - 1, 0, steps.splice(i, 1)[0]); changed(); renderEditor(); } },
      { label: 'Move down', icon: 'chev', disabled: i === steps.length - 1, run: function() { steps.splice(i + 1, 0, steps.splice(i, 1)[0]); changed(); renderEditor(); } },
      { label: 'Duplicate', icon: 'dup', run: function() {
        var c = deep(s); c.id = newStepId(); c.name = (s.name || KIND[s.kind].label) + ' (copy)';
        steps.splice(i + 1, 0, c); EDIT.open[c.id] = true; changed(); renderEditor();
      } },
      '-',
      { label: 'Delete step', icon: 'delete', danger: true, run: function() { steps.splice(i, 1); changed(); renderEditor(); } }
    ]);
  });
  more.setAttribute('aria-haspopup', 'menu');
  var caret = h('button', { type: 'button', class: 'au-btn au-iconbtn au-caret', 'aria-expanded': open ? 'true' : 'false',
    'aria-label': (open ? 'Collapse' : 'Expand') + ' step ' + (i + 1), title: open ? 'Collapse' : 'Expand',
    on: { click: function() { EDIT.open[s.id] = !open; renderEditor(); } } }, ic('chev'));
  var card = h('div', { class: 'au-card au-step' + (open ? '' : ' au-collapsed') + (probs.length ? ' au-card-bad' : ''), dataset: { step: s.id } },
    h('div', { class: 'au-step-head' },
      h('span', { class: 'au-num', 'aria-hidden': 'true' }, String(i + 1)),
      ic(KIND[s.kind].icon, 'au-kind'), name, info({ name: s.name || KIND[s.kind].label, text: 'A later step can use what this one gave back.', details: [{ title: 'Step ID', value: s.id }, { title: 'Kind', value: s.kind }, { title: 'Refer to its result as', value: '{{steps.' + s.id + '.output}}' }] }), chips,
      h('span', { class: 'au-step-tools' }, recipeState() ? null : [tryButton(s), caret, more])));
  var sum = EDIT.mode === 'simple' ? plainSummary(s) : stepSummary(s);
  if (!open) add(card, h('div', { class: 'au-step-sum' + (EDIT.mode === 'simple' ? ' au-step-sum-plain' : ''), title: sum }, sum));
  probs.forEach(function(p) { add(card, h('div', { class: 'au-step-err', role: 'alert' }, p)); });
  if (!recipeState()) add(card, tryResult(s));
  if (open) {
    add(card, stepDetails(s));
    FIELD_CTX = { step: s };
    try {
      add(card, h('div', { class: 'au-step-body au-stack' }, stepForm(s, i)));
      if (s.kind !== 'condition') add(card, stepOptions(s, i));
    } finally { FIELD_CTX = null; }
  }
  return card;
}

// Options (collapsed): machine (not for scripts: their form has it),
// condition, continue on error, retries, timeout.
function stepOptions(s, i) {
  var open = !!EDIT.opts[s.id];
  var sum = [];
  if (s.kind !== 'script') sum.push(s.peer ? 'on ' + peerName(s.peer) : 'this machine');
  sum.push(s.when ? 'only if ' + s.when : 'no condition');
  sum.push(s.continue_on_error ? 'may fail' : 'stop the run on error');
  sum.push(s.retries ? 'retries ' + s.retries : 'no retries');
  var head = h('button', { type: 'button', class: 'au-opts', 'aria-expanded': open ? 'true' : 'false',
    on: { click: function() { EDIT.opts[s.id] = !open; renderEditor(); } } },
    ic(open ? 'chev' : 'chevr'), h('span', null, 'Options'), h('span', { class: 'au-opts-sum' }, sum.join(' · ')));
  if (!open) return head;
  var body = h('div', { class: 'au-optsbody au-stack' });
  var row = h('div', { class: 'au-grid2' });
  if (s.kind !== 'script') add(row, field('Machine', 'peer', machineSelect(s, 'au-m-' + s.id), 'au-m-' + s.id));
  add(row, field('Retries', 'retries', h('select', { class: 'au-in', id: 'au-r-' + s.id, dataset: { f: 'retries-' + s.id }, on: { change: function() { s.retries = +this.value; changed(); } } },
    [0, 1, 2, 3, 4, 5].map(function(n) { return h('option', { value: String(n), selected: (s.retries || 0) === n }, n ? String(n) : 'None'); })), 'au-r-' + s.id, 'Waits 2, 4, 8… seconds between tries.'));
  if (s.kind !== 'script') add(row, field('Timeout, seconds', 'timeout_secs', numberInput(s, 'timeout_secs', 'au-t-' + s.id, 1, 3600), 'au-t-' + s.id, null, null, '1 to 3600.'));
  add(body, row);
  add(body, field('Only if', 'when', tplWrap(h('input', { class: 'au-in' + (/\{\{/.test(s.when || '') ? ' au-hastpl' : ''), id: 'au-w-' + s.id, value: s.when || '', placeholder: 'Always', dataset: { f: 'when-' + s.id },
    on: { input: function() { s.when = this.value || null; this.classList.toggle('au-hastpl', /\{\{/.test(this.value)); changed(); } } }), sourcesFor(i)), null,
    'Skipped unless this is true. False is false, 0, null, empty or "false".', 'optional', 'A value from an earlier step; false, 0 and empty stop here.'));
  add(body, ckBox('May fail without stopping the run', !!s.continue_on_error, function() { s.continue_on_error = this.checked; changed(); }, { k: 'continue_on_error', dataset: { f: 'coe-' + s.id } }));
  if (s.peer && s.kind !== 'script') add(body, peerNote(s.peer));
  return h('div', null, head, body);
}
function machineSelect(s, id, onchange) {
  var peers = (STATE.catalog && STATE.catalog.peers) || [];
  return h('select', { class: 'au-in', id: id, dataset: { f: id }, on: { change: function() {
    s.peer = this.value || null; changed(); if (onchange) onchange(); else renderEditor();
  } } }, h('option', { value: '', selected: !s.peer }, 'This machine'),
    peers.map(function(p) { return h('option', { value: p.id, selected: p.id === s.peer }, p.name || p.id); }),
    s.peer && !peers.some(function(p) { return p.id === s.peer; }) ? h('option', { value: s.peer, selected: true }, s.peer + ' (not connected)') : null);
}
function peerNote(peer) {
  return h('div', { class: 'au-note' }, ic('lock'), h('span', null, 'Credentials go to ' + peerName(peer) + ' only as part of this step, over the encrypted peer link.'));
}
function numberInput(obj, k, id, min, max) {
  return h('input', { class: 'au-in au-mono', id: id, type: 'number', min: String(min), max: String(max), value: obj[k] == null ? '' : String(obj[k]), inputmode: 'numeric', dataset: { f: id },
    on: { input: function() { var v = parseInt(this.value, 10); obj[k] = isNaN(v) ? null : v; changed(); } } });
}

// Options of the whole automation (collapsed under the steps).
function automationOptions() {
  var rec = EDIT.rec;
  var open = EDIT.autoOpts;
  var others = (STATE.list || []).filter(function(a) { return a.id !== rec.id; });
  var fail_ = rec.on_failure ? (others.filter(function(a) { return a.id === rec.on_failure; })[0] || { name: rec.on_failure }).name : 'nothing';
  var head = h('button', { type: 'button', class: 'au-opts au-opts-top', 'aria-expanded': open ? 'true' : 'false', on: { click: function() { EDIT.autoOpts = !open; renderEditor(); } } },
    ic(open ? 'chev' : 'chevr'), h('span', null, 'Automation options'),
    h('span', { class: 'au-opts-sum' }, 'if already running: ' + (rec.concurrency || 'skip') + ' · run timeout ' + duration((rec.timeout_secs || 3600) * 1000) + ' · on failure: ' + fail_));
  var card = h('div', { class: 'au-card au-autoopts' }, head);
  if (!open) return card;
  var body = h('div', { class: 'au-optsbody au-stack' });
  add(body, h('div', { class: 'au-grid2' },
    field('If it’s already running', 'concurrency', h('select', { class: 'au-in', id: 'au-conc', dataset: { f: 'conc' }, on: { change: function() { rec.concurrency = this.value; changed(); } } },
      h('option', { value: 'skip', selected: rec.concurrency !== 'queue' }, 'Skip this run'), h('option', { value: 'queue', selected: rec.concurrency === 'queue' }, 'Queue it (at most 10)')), 'au-conc'),
    field('Run timeout, seconds', 'timeout_secs', numberInput(rec, 'timeout_secs', 'au-rto', 1, 86400), 'au-rto')));
  add(body, field('On failure, start', 'on_failure', h('select', { class: 'au-in', id: 'au-onf', dataset: { f: 'onf' }, on: { change: function() { rec.on_failure = this.value || null; changed(); } } },
    h('option', { value: '', selected: !rec.on_failure }, 'Nothing'),
    others.map(function(a) { return h('option', { value: a.id, selected: a.id === rec.on_failure }, a.name || a.id); })), 'au-onf',
    'That automation gets this run as {{trigger.data.run}}, with the automation and the error.'));
  add(card, body);
  return card;
}

// ---------------------------------------------------------------- template picker

// Every field that takes templates gets a { } button. The picker lists the
// trigger's fields, each earlier step's outputs (values from the last run
// when there is one), the run, and credential names; Enter inserts {{…}} at
// the caret. A field holding a template switches to Newbound Mono.
function tplWrap(input, sources) {
  var wrap = h('div', { class: 'au-tplwrap' });
  var sel = { s: null, e: null };
  var b = h('button', { type: 'button', class: 'au-tplbtn', 'aria-label': 'Insert a field', title: 'Insert a field', 'aria-haspopup': 'dialog', 'aria-expanded': 'false',
    on: { mousedown: function() { sel.s = input.selectionStart; sel.e = input.selectionEnd; },
      click: function(e) {
        e.stopPropagation();
        if (POP && POP.button === b) { closePop(true); return; }
        if (sel.s == null) { sel.s = input.selectionStart; sel.e = input.selectionEnd; }
        openPicker(wrap, input, b, sources || sourcesFor(EDIT ? EDIT.rec.steps.length : 0), sel);
      } } }, '{ }');
  add(wrap, input, b);
  input.addEventListener('keydown', function(e) {
    // Ctrl/Cmd + Space opens the picker from the keyboard too.
    if ((e.ctrlKey || e.metaKey) && e.key === ' ') { e.preventDefault(); b.click(); }
  });
  if (input.tagName === 'INPUT') chipFor(wrap, input, b);
  return wrap;
}
function short(v) {
  if (v === undefined) return '';
  var s = typeof v === 'string' ? JSON.stringify(v) : JSON.stringify(v);
  if (s == null) return '';
  return s.length > 34 ? s.slice(0, 33) + '…' : s;
}
function flatten(obj, prefix, out, depth) {
  Object.keys(obj).forEach(function(k) {
    if (!/^[A-Za-z0-9_-]+$/.test(k)) return;
    var v = obj[k], p = prefix + '.' + k;
    out.push({ path: p, hint: Array.isArray(v) ? (v.length ? 'list of ' + v.length : 'empty list') : (v && typeof v === 'object') ? 'object' : v === null ? 'nothing' : short(v) });
    if (depth > 1 && v && typeof v === 'object' && !Array.isArray(v)) flatten(v, p, out, depth - 1);
  });
}
var ACTION_OUTPUT = {
  zip: ['ok', 'path', 'bytes', 'files'], browse: ['path', 'folders', 'files', 'more'], disks: ['any_over', 'none_over', 'over', 'disks'],
  check_site: ['up', 'down', 'http_status', 'ms', 'error'], peer_online: ['online', 'offline', 'name']
};
var KNOWN_OUTPUT = {
  script: ['stdout', 'stderr', 'exit_code', 'timed_out'],
  http: ['http_status', 'json', 'body_text', 'headers'],
  mcp: ['structured', 'text', 'content'],
  command: [],
  condition: ['value']
};
function stepFields(s) {
  var base = 'steps.' + s.id;
  var lr = EDIT.lastRun && (EDIT.lastRun.steps || []).filter(function(x) { return x.id === s.id; })[0];
  if (lr && lr.status === 'skipped' && !lr.output) lr = null;
  var out = [
    { path: base + '.ok', hint: lr ? (lr.status === 'ok' ? 'yes' : 'no') : 'not run yet', dim: !lr },
    { path: base + '.ms', hint: lr ? duration(lr.ms) : 'not run yet', dim: !lr },
    { path: base + '.error', hint: lr ? (lr.error ? short(lr.error) : 'none') : 'not run yet', dim: !lr }
  ];
  var p = s.params || {};
  var known = s.kind === 'command' && p.lib === 'automations' && p.ctl === 'actions' ? ACTION_OUTPUT[p.cmd] : null;
  if (lr && lr.output && typeof lr.output === 'object') flatten(lr.output, base + '.output', out, 2);
  else if (known) known.forEach(function(k) { out.push({ path: base + '.output.' + k, hint: 'not run yet', dim: true }); });
  else if (s.kind === 'command') out.push({ path: base + '.output', hint: 'the command’s reply', dim: true });
  else KNOWN_OUTPUT[s.kind].forEach(function(k) { out.push({ path: base + '.output.' + k, hint: 'not run yet', dim: true }); });
  return out;
}
function sourcesFor(i) {
  return function() {
    var groups = [];
    var t = EDIT.rec.trigger || {};
    var lt = EDIT.lastRun && EDIT.lastRun.trigger;
    var trig;
    if (t.kind === 'schedule') trig = [{ path: 'trigger.at', hint: 'when it fired (ms)' }];
    else if (t.kind === 'webhook') trig = [{ path: 'trigger.body', hint: 'the request body' }, { path: 'trigger.query', hint: 'URL parameters' },
      { path: 'trigger.headers', hint: 'selected headers' }, { path: 'trigger.method', hint: 'GET, POST…' }];
    else if (t.kind === 'event') {
      trig = [{ path: 'trigger.data', hint: 'the event data' }];
      Object.keys(t.match || {}).forEach(function(k) { trig.push({ path: 'trigger.data.' + k, hint: short(t.match[k]) }); });
      if (lt && lt.data && typeof lt.data === 'object') flatten(lt.data, 'trigger.data', trig, 1);
    } else trig = [{ path: 'trigger.data', hint: 'what Run was given' }];
    groups.push({ title: 'Trigger', items: dedupe(trig) });
    var lr = EDIT.lastRun;
    var fresh = lr ? 'last run ' + relTime(lr.started) : 'not run yet';
    EDIT.rec.steps.slice(0, i).forEach(function(s, k) {
      groups.push({ title: (k + 1) + ' · ' + (s.name || KIND[s.kind].label) + ' — ' + fresh, items: stepFields(s) });
    });
    groups.push({ title: 'Run', items: [{ path: 'run.id', hint: '' }, { path: 'automation.name', hint: short(EDIT.rec.name) }] });
    var creds = ((STATE.vault && STATE.vault.entries) || []).map(function(e) { return { path: 'secret:' + e.name, hint: e.kind }; });
    if (creds.length) groups.push({ title: 'Credentials', items: creds });
    return groups;
  };
}
function dedupe(items) { var seen = {}; return items.filter(function(it) { if (seen[it.path]) return false; seen[it.path] = 1; return true; }); }

var TPLSEQ = 0;
function openPicker(wrap, input, b, sources, sel) {
  var groups = sources();
  var lid = 'au-tpl-' + (++TPLSEQ);
  var search = h('input', { class: 'au-in', placeholder: 'Search fields', 'aria-label': 'Search fields', role: 'combobox', 'aria-expanded': 'true', 'aria-controls': lid, 'aria-autocomplete': 'list' });
  var list = h('div', { class: 'au-tpllist', role: 'listbox', id: lid, 'aria-label': 'Fields' });
  var pop = h('div', { class: 'au-pop au-tplpick', role: 'dialog', 'aria-label': 'Insert a field' },
    h('div', { class: 'au-tplsearch' }, ic('search'), search), list,
    h('div', { class: 'au-tplfoot au-hint' }, '↑ ↓ move · Enter inserts · Esc closes. Values are from the last run.'));
  var rows = [], cur = 0;
  function hl(i) {
    if (!rows.length) return;
    cur = (i + rows.length) % rows.length;
    rows.forEach(function(r, k) { r.classList.toggle('au-hl', k === cur); r.setAttribute('aria-selected', k === cur ? 'true' : 'false'); });
    search.setAttribute('aria-activedescendant', rows[cur].id);
    rows[cur].scrollIntoView({ block: 'nearest' });
  }
  function draw() {
    var q = search.value.trim().toLowerCase();
    clear(list); rows = [];
    groups.forEach(function(g) {
      var m = g.items.filter(function(it) { return !q || it.path.toLowerCase().indexOf(q) !== -1 || fieldLabel(it.path).toLowerCase().indexOf(q) !== -1; });
      if (!m.length) return;
      add(list, h('div', { class: 'au-tplgrp', role: 'presentation' }, g.title));
      m.forEach(function(it) {
        var row = h('div', { class: 'au-tplrow', role: 'option', id: lid + '-' + rows.length, title: '{{' + it.path + '}}', dataset: { path: it.path }, on: { mousedown: function(e) { e.preventDefault(); pick(it.path); } } },
          h('span', { class: 'au-tplname' }, h('span', { class: 'au-tplname-t' }, fieldLabel(it.path))),
          h('span', { class: 'au-tplval' + (it.dim ? ' au-tplval-dim' : ''), title: it.hint || '' }, it.hint || ''));
        rows.push(row); add(list, row);
      });
    });
    if (!rows.length) add(list, h('div', { class: 'au-tplempty' }, 'Nothing matches.'));
    hl(0);
  }
  function pick(path) {
    var text = '{{' + path + '}}';
    var s = sel.s == null ? input.value.length : sel.s, e = sel.e == null ? s : sel.e;
    input.value = input.value.slice(0, s) + text + input.value.slice(e);
    closePop();
    input.focus();
    input.setSelectionRange(s + text.length, s + text.length);
    sel.s = sel.e = null;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    if (wrap.syncChip) wrap.syncChip(true);
  }
  search.addEventListener('input', draw);
  search.addEventListener('keydown', function(e) {
    if (e.key === 'ArrowDown') { e.preventDefault(); hl(cur + 1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); hl(cur - 1); }
    else if (e.key === 'Enter') { e.preventDefault(); if (rows[cur]) pick(rows[cur].dataset.path); }
    else if (e.key === 'Tab') { closePop(); }
  });
  pop.style.top = (input.offsetTop + input.offsetHeight + 6) + 'px';
  draw();
  openPop(wrap, b, pop, search);
}

// ---------------------------------------------------------------- step forms (U3)

function stepForm(s, i) {
  var f = { command: commandForm, script: scriptForm, http: httpForm, mcp: mcpForm, condition: conditionForm }[s.kind];
  return f ? f(s, i) : h('p', { class: 'au-err' }, 'This step kind (' + s.kind + ') has no form here.');
}
function hasTpl(v) { return /\{\{/.test(v || ''); }
// A one-line text field bound to obj[k] that takes templates.
function textField(obj, k, id, o) {
  o = o || {};
  var v = obj[k] == null ? '' : String(obj[k]);
  var inp = h('input', { class: 'au-in' + (o.mono || hasTpl(v) ? ' au-hastpl' : ''), id: id, value: v, placeholder: o.placeholder || null, dataset: { f: id },
    on: { input: function() { obj[k] = this.value; if (!o.mono) this.classList.toggle('au-hastpl', hasTpl(this.value)); changed(); if (o.after) o.after(); } } });
  return o.templates === false ? inp : tplWrap(inp, o.sources);
}
// A textarea that grows to 20 lines, then scrolls; Tab inserts two spaces.
function codeArea(value, id, oninput, o) {
  o = o || {};
  var ta = h('textarea', { class: 'au-ta', id: id, spellcheck: 'false', rows: String(o.rows || 3), wrap: o.wrap === false ? 'off' : null, dataset: { f: id }, placeholder: o.placeholder || null });
  ta.value = value || '';
  function fit() {
    var lines = Math.min(20, Math.max(o.rows || 3, ta.value.split('\n').length));
    ta.rows = lines;
  }
  ta.addEventListener('input', function() { fit(); oninput(ta.value, ta); });
  ta.addEventListener('keydown', function(e) {
    if (e.key === 'Tab' && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      ta.setRangeText('  ', ta.selectionStart, ta.selectionEnd, 'end');
      ta.dispatchEvent(new Event('input', { bubbles: true }));
    }
  });
  fit();
  return ta;
}
// JSON in a mono textarea, checked as you type (templates count as valid).
function jsonArea(value, id, onvalue, o) {
  var err = h('div', { class: 'au-err', hidden: true });
  var text = value === undefined ? '' : typeof value === 'string' && o && o.raw ? value : JSON.stringify(value, null, 2);
  var ta = codeArea(text, id, function(t) {
    if (!t.trim()) { err.hidden = true; ta.classList.remove('au-bad'); onvalue(undefined); return; }
    try { onvalue(JSON.parse(t)); err.hidden = true; ta.classList.remove('au-bad'); }
    catch (x) {
      if (/^\s*\{\{[^{}]+\}\}\s*$/.test(t)) { onvalue(t.trim()); err.hidden = true; ta.classList.remove('au-bad'); return; }
      err.textContent = 'Not valid JSON yet: ' + x.message; err.hidden = false; ta.classList.add('au-bad');
    }
  }, { rows: (o && o.rows) || 3 });
  return [tplWrap(ta, o && o.sources), err];
}

// ---- command: one searchable picker, then a form from the command's params
function cmdLabel(c) { return c.lib + ' · ' + c.ctl + ' · ' + c.cmd; }
function plain(html) { return String(html || '').replace(/<br\s*\/?>/gi, ' ').replace(/<[^>]*>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&').replace(/\s+/g, ' ').trim(); }
function findCommand(p) {
  return ((STATE.catalog && STATE.catalog.commands) || []).filter(function(c) { return c.lib === p.lib && c.ctl === p.ctl && c.cmd === p.cmd; })[0];
}
function commandForm(s, i) {
  if (EDIT.mode === 'simple' && isAction(s)) return actionForm(s, i);
  var p = s.params; if (!p.params) p.params = {};
  var cur = findCommand(p);
  var id = 'au-cmd-' + s.id;
  var input = h('input', { class: 'au-in au-mono', id: id, value: p.cmd ? (cur ? cmdLabel(cur) : p.lib + ' · ' + p.ctl + ' · ' + p.cmd) : '', placeholder: 'Search: peer, backup, echo…',
    role: 'combobox', 'aria-expanded': 'false', 'aria-autocomplete': 'list', autocomplete: 'off', dataset: { f: id } });
  var wrap = h('div', { class: 'au-cmdpick' }, input);
  var listId = id + '-list';
  function openList() {
    var q = input.value.trim().toLowerCase().replace(/[·.]/g, ' ').split(/\s+/).filter(Boolean);
    var all = (STATE.catalog && STATE.catalog.commands) || [];
    var m = all.filter(function(c) {
      var hay = (c.lib + ' ' + c.ctl + ' ' + c.cmd + ' ' + plain(c.desc)).toLowerCase();
      return q.every(function(w) { return hay.indexOf(w) !== -1; });
    }).slice(0, 60);
    var list = h('div', { class: 'au-pop au-cmdlist', role: 'listbox', id: listId, 'aria-label': 'Commands' });
    var rows = [], cur = 0;
    m.forEach(function(c, k) {
      var r = h('div', { class: 'au-cmdrow', role: 'option', id: listId + '-' + k, on: { mousedown: function(e) { e.preventDefault(); pick(c); } } },
        h('code', null, cmdLabel(c)), h('span', null, plain(c.desc)));
      rows.push(r); add(list, r);
    });
    if (!m.length) add(list, h('div', { class: 'au-tplempty' }, 'No command matches.'));
    function hl(k) { if (!rows.length) return; cur = (k + rows.length) % rows.length; rows.forEach(function(r, j) { r.classList.toggle('au-hl', j === cur); r.setAttribute('aria-selected', j === cur ? 'true' : 'false'); }); input.setAttribute('aria-activedescendant', rows[cur].id); rows[cur].scrollIntoView({ block: 'nearest' }); }
    input.onkeydown = function(e) {
      if (e.key === 'ArrowDown') { e.preventDefault(); hl(cur + 1); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); hl(cur - 1); }
      else if (e.key === 'Enter') { e.preventDefault(); if (m[cur]) pick(m[cur]); }
      else if (e.key === 'Escape') { e.preventDefault(); closePop(); }
    };
    list.style.top = (input.offsetHeight + 6) + 'px';
    if (POP && POP.button === input) { POP.el.replaceWith(list); POP.el = list; } else openPop(wrap, input, list);
    input.setAttribute('aria-expanded', 'true');
    hl(0);
  }
  function pick(c) {
    var old = p.params || {};
    p.lib = c.lib; p.ctl = c.ctl; p.cmd = c.cmd; p.params = {};
    (c.params || []).forEach(function(x) { if (old.hasOwnProperty(x.name)) p.params[x.name] = old[x.name]; });
    closePop(); changed(); renderEditor();
  }
  input.addEventListener('focus', openList);
  input.addEventListener('input', openList);
  input.addEventListener('blur', function() { setTimeout(function() { if (POP && POP.button === input) closePop(); input.setAttribute('aria-expanded', 'false'); }, 150); });
  var out = [field('Command', p.cmd ? p.lib + '.' + p.ctl + '.' + p.cmd : null, wrap, id)];
  if (cur && cur.desc) out.push(h('div', { class: 'au-cmddesc' }, plain(cur.desc)));
  if (p.cmd && !cur) out.push(h('div', { class: 'au-err' }, 'This instance has no command ' + p.lib + '.' + p.ctl + '.' + p.cmd + '.'));
  if (cur) {
    var ps = (cur.params || []).filter(function(x) { return !/^nn_/.test(x.name); });
    if (!ps.length) out.push(h('p', { class: 'au-dim au-small' }, 'This command takes no parameters.'));
    var grid = h('div', { class: 'au-stack' });
    ps.forEach(function(x) {
      var fid = 'au-cp-' + s.id + '-' + x.name;
      var json = /JSON|Any/.test(x.type);
      var v = p.params[x.name];
      var ctl;
      if (json) {
        var parts = jsonArea(v === undefined ? undefined : v, fid, function(val) { if (val === undefined) delete p.params[x.name]; else p.params[x.name] = val; changed(); }, { sources: sourcesFor(i), rows: 2 });
        if (v === undefined) parts[0].querySelector('textarea').value = '';
        ctl = parts;
      } else if (x.type === 'Boolean') {
        ctl = h('select', { class: 'au-in', id: fid, dataset: { f: fid }, on: { change: function() { if (this.value === '') delete p.params[x.name]; else p.params[x.name] = this.value === 'true'; changed(); } } },
          h('option', { value: '', selected: v === undefined }, 'Not set'), h('option', { value: 'true', selected: v === true }, 'true'), h('option', { value: 'false', selected: v === false }, 'false'));
      } else {
        ctl = textField(p.params, x.name, fid, { sources: sourcesFor(i), placeholder: x.type });
        if (/Integer|Float/.test(x.type)) ctl.querySelector('input').addEventListener('input', function() {
          var t = this.value.trim(); if (t !== '' && !hasTpl(t) && !isNaN(Number(t))) p.params[x.name] = Number(t);
        });
      }
      grid.appendChild(h('div', { class: 'au-field' },
        h('label', { class: 'au-lbl au-lbl-param', for: fid }, x.name, h('span', { class: 'au-lbl-opt' }, x.type)),
        ctl, detBlock('params.' + x.name, null)));
    });
    out.push(grid);
  }
  if (s.peer) out.push(peerNote(s.peer));
  return out;
}

// ---- script: machine, its shells, the script, folder, timeout, environment
var SHELLS = {};
function loadShells(peer) {
  var k = peer || '';
  if (SHELLS[k]) return;
  SHELLS[k] = { loading: true };
  call('scripts', 'shells', {}, function(r) {
    var e = fail(r);
    SHELLS[k] = e ? { error: e } : r;
    if (EDIT) renderEditor();
  }, peer || null);
}
function scriptForm(s, i) {
  var p = s.params;
  if (p.env == null) p.env = {};
  var k = s.peer || '';
  loadShells(s.peer);
  var sh = SHELLS[k] || { loading: true };
  var shellSel = h('select', { class: 'au-in', id: 'au-sh-' + s.id, disabled: !!sh.loading, dataset: { f: 'au-sh-' + s.id }, on: { change: function() { p.shell = this.value; changed(); } } });
  if (sh.loading) add(shellSel, h('option', null, 'Looking at ' + peerName(s.peer) + '…'));
  else if (sh.error) add(shellSel, h('option', { value: p.shell || '' }, p.shell || 'Default shell'));
  else {
    add(shellSel, h('option', { value: '', selected: !p.shell }, (sh.default || 'default') + ' (default)'));
    (sh.shells || []).forEach(function(x) { if (x.name !== sh.default) add(shellSel, h('option', { value: x.name, selected: p.shell === x.name, title: x.version || x.path }, x.name)); });
    if (p.shell && p.shell !== sh.default && !(sh.shells || []).some(function(x) { return x.name === p.shell; }))
      add(shellSel, h('option', { value: p.shell, selected: true }, p.shell + ' (not on ' + peerName(s.peer) + ')'));
    if (p.shell === sh.default) shellSel.value = '';
  }
  var out = [h('div', { class: 'au-grid2' },
    field('Machine', 'peer', machineSelect(s, 'au-m-' + s.id), 'au-m-' + s.id),
    field('Shell', 'shell', shellSel, 'au-sh-' + s.id, sh.os_label && !sh.error ? sh.os_label + (sh.machine ? ' · ' + sh.machine : '') : null))];
  if (sh.error) out.push(h('div', { class: 'au-err' }, 'Could not list the shells on ' + peerName(s.peer) + ': ' + sh.error));
  if (sh.as_root) out.push(h('div', { class: 'au-note au-note-danger' }, ic('info'), h('span', null, 'Newbound runs as root on ' + peerName(s.peer) + ', so this script runs as root too.')));
  out.push(field('Script', 'script', tplWrap(codeArea(p.script, 'au-sc-' + s.id, function(t) { p.script = t; changed(); }, { rows: 3, wrap: false, placeholder: 'echo "hello"' }), sourcesFor(i)), 'au-sc-' + s.id));
  out.push(h('div', { class: 'au-grid2' },
    field('Working folder', 'cwd', textField(p, 'cwd', 'au-wd-' + s.id, { sources: sourcesFor(i), mono: true }), 'au-wd-' + s.id, 'Empty: runtime/automations/work on that machine.', 'optional'),
    field('Timeout, seconds', 'timeout_secs', numberInput(s, 'timeout_secs', 'au-to-' + s.id, 1, 86400), 'au-to-' + s.id, 'The script is stopped, with everything it started, after this.', null, '1 to 86400 (a day).')));
  out.push(h('div', { class: 'au-field' }, h('div', { class: 'au-lbl' }, 'Environment', key('env', 'Environment')),
    kvRows(p.env, { keyLabel: 'Variable name', valueLabel: 'value', addLabel: 'Add variable', newKey: 'NAME', prefix: 'env-' + s.id, sources: sourcesFor(i) })));
  out.push(h('div', { class: 'au-note' }, ic('lock'), h('span', null,
    s.peer ? 'Credentials go to ' + peerName(s.peer) + ' only as part of this step, over the encrypted peer link. ' : 'Credentials are filled in on this machine just before the step runs, and masked in its output. ',
    h('a', { class: 'au-link', href: '#', on: { click: function(e) { e.preventDefault(); adminRightsDialog(); } } }, 'Running a command that needs admin rights'))));
  return out;
}

// ---- HTTP request
function httpForm(s, i) {
  var p = s.params;
  if (!p.headers) p.headers = {};
  if (!p.query) p.query = {};
  var body = p.json !== undefined ? 'json' : p.form !== undefined ? 'form' : p.body !== undefined ? 'text' : 'none';
  var method = h('select', { class: 'au-in au-mono', 'aria-label': 'Method', dataset: { f: 'au-hm-' + s.id }, on: { change: function() { p.method = this.value; changed(); } } },
    ['GET', 'POST', 'PUT', 'PATCH', 'DELETE', 'HEAD'].map(function(m) { return h('option', { selected: (p.method || 'GET') === m }, m); }));
  var out = [field('Request', 'method · url', h('div', { class: 'au-reqrow' }, method,
    textField(p, 'url', 'au-u-' + s.id, { sources: sourcesFor(i), placeholder: 'https://example.com/hook', mono: true })), 'au-u-' + s.id)];
  out.push(h('div', { class: 'au-grid2' },
    h('div', { class: 'au-field' }, h('div', { class: 'au-lbl' }, 'Headers', key('headers', 'Headers')),
      kvRows(p.headers, { keyLabel: 'Header name', valueLabel: 'value', addLabel: 'Add header', newKey: 'Header', prefix: 'hh-' + s.id, sources: sourcesFor(i) })),
    h('div', { class: 'au-field' }, h('div', { class: 'au-lbl' }, 'Query', key('query', 'Query')),
      kvRows(p.query, { keyLabel: 'Parameter', valueLabel: 'value', addLabel: 'Add parameter', newKey: 'name', prefix: 'hq-' + s.id, sources: sourcesFor(i) }))));
  var bf = h('div', { class: 'au-field' }, h('div', { class: 'au-lbl' }, 'Body', key(body === 'none' ? 'body' : body === 'text' ? 'body' : body, 'Body')),
    seg([['none', 'None'], ['json', 'JSON'], ['form', 'Form'], ['text', 'Text']], body, 'Body of step ' + (i + 1), function(k) {
      delete p.json; delete p.form; delete p.body;
      if (k === 'json') p.json = {}; if (k === 'form') p.form = {}; if (k === 'text') p.body = '';
      changed(); renderEditor();
    }));
  if (body === 'json') { var parts = jsonArea(p.json, 'au-hj-' + s.id, function(v) { p.json = v === undefined ? {} : v; changed(); }, { sources: sourcesFor(i), rows: 3 }); parts[0].style.marginTop = '8px'; parts[0].querySelector('textarea').setAttribute('aria-label', 'JSON body'); add(bf, parts); }
  if (body === 'form') add(bf, h('div', { style: 'margin-top:8px' }, kvRows(p.form, { keyLabel: 'Field', valueLabel: 'value', addLabel: 'Add field', newKey: 'field', prefix: 'hf-' + s.id, sources: sourcesFor(i) })));
  if (body === 'text') { var w = tplWrap(codeArea(p.body, 'au-hb-' + s.id, function(t) { p.body = t; changed(); }, { rows: 3 }), sourcesFor(i)); w.style.marginTop = '8px'; w.querySelector('textarea').setAttribute('aria-label', 'Text body'); add(bf, w); }
  out.push(bf);
  var exp = h('input', { class: 'au-in au-mono', id: 'au-ex-' + s.id, value: (p.expect || []).join(', '), placeholder: '200–299', dataset: { f: 'au-ex-' + s.id },
    on: { input: function() {
      var list = this.value.split(/[\s,]+/).filter(Boolean).map(Number);
      p.expect = list.length && list.every(function(n) { return n >= 100 && n <= 599 && n === Math.floor(n); }) ? list : (this.value.trim() ? p.expect : null);
      this.classList.toggle('au-bad', !!this.value.trim() && !list.every(function(n) { return n >= 100 && n <= 599; }));
      changed();
    } } });
  out.push(h('div', { class: 'au-grid2' },
    field('Expected status codes', 'expect', exp, 'au-ex-' + s.id, 'Any other status fails the step.', null, 'Codes separated by commas. Empty means 200–299.'),
    field('Timeout, seconds', 'timeout_secs', numberInput(s, 'timeout_secs', 'au-ht-' + s.id, 1, 600), 'au-ht-' + s.id, null, null, '1 to 600.')));
  if (s.peer) out.push(peerNote(s.peer));
  return out;
}

// ---- MCP tool: server, tool (description as text), a form from its schema
var TOOLS = {};
function loadTools(server) {
  if (!server || TOOLS[server]) return;
  TOOLS[server] = { loading: true };
  call('mcp', 'tools', { server: server, refresh: false }, function(r) {
    var e = fail(r);
    TOOLS[server] = e ? { error: e, detail: r && r.detail } : { tools: r.tools || [] };
    if (EDIT) renderEditor();
  });
}
function serverState(sv) {
  var st = sv.status || {};
  if (st.needs_sign_in) return 'needs sign-in';
  if (st.connected) return 'connected';
  if (st.state === 'error') return 'not connecting';
  return 'not connected';
}
function mcpForm(s, i) {
  var p = s.params; if (!p.args || typeof p.args !== 'object') p.args = {};
  var servers = STATE.servers || [];
  var sv = servers.filter(function(x) { return x.id === p.server; })[0];
  var srvSel = h('select', { class: 'au-in', id: 'au-ms-' + s.id, dataset: { f: 'au-ms-' + s.id }, on: { change: function() { p.server = this.value; p.tool = ''; p.args = {}; p.fingerprint = null; changed(); renderEditor(); } } },
    h('option', { value: '', selected: !p.server }, servers.length ? 'Choose a server' : 'No servers in Connections'),
    servers.map(function(x) { return h('option', { value: x.id, selected: x.id === p.server }, x.name + ' · ' + serverState(x)); }),
    p.server && !sv ? h('option', { value: p.server, selected: true }, p.server + ' (removed)') : null);
  var out = [];
  var dot = sv ? h('span', { class: 'au-dot au-dot-' + (sv.status && sv.status.connected ? 'on' : sv.status && sv.status.state === 'error' ? 'err' : 'off'), 'aria-hidden': 'true' }) : null;
  out.push(field('Server', 'server', h('div', { class: 'au-srvrow' }, dot, srvSel), 'au-ms-' + s.id));
  if (p.server) loadTools(p.server);
  var T = p.server ? TOOLS[p.server] || { loading: true } : null;
  var tool = T && T.tools ? T.tools.filter(function(t) { return t.name === p.tool; })[0] : null;
  if (T) {
    var toolSel = h('select', { class: 'au-in au-mono', id: 'au-mt-' + s.id, disabled: !T.tools, dataset: { f: 'au-mt-' + s.id }, on: { change: function() {
      var t = T.tools.filter(function(x) { return x.name === this.value; }, this)[0];
      p.tool = this.value; p.args = {}; p.fingerprint = t ? t.fingerprint : null; changed(); renderEditor();
    } } });
    if (T.loading) add(toolSel, h('option', null, 'Asking ' + (sv ? sv.name : 'the server') + ' for its tools…'));
    else if (T.error) add(toolSel, h('option', { value: p.tool || '' }, p.tool || 'No tools'));
    else {
      add(toolSel, h('option', { value: '', selected: !p.tool }, T.tools.length ? 'Choose a tool' : 'This server has no tools'));
      T.tools.forEach(function(t) { add(toolSel, h('option', { value: t.name, selected: t.name === p.tool }, t.name)); });
      if (p.tool && !tool) add(toolSel, h('option', { value: p.tool, selected: true }, p.tool + ' (gone from this server)'));
    }
    out.push(field('Tool', p.tool || 'tool', toolSel, 'au-mt-' + s.id));
    if (T.error) out.push(h('div', { class: 'au-err' }, T.error), errDetail(T.detail));
  }
  if (tool) {
    if (tool.description) out.push(h('div', { class: 'au-cmddesc' }, tool.description));
    if (p.fingerprint && tool.fingerprint && p.fingerprint !== tool.fingerprint) {
      EDIT.newFp = EDIT.newFp || {}; EDIT.newFp[s.id] = tool.fingerprint;
      out.push(h('div', { class: 'au-banner-danger', role: 'alert' }, ic('info'), h('span', null, 'This tool changed on ' + (sv ? sv.name : p.server) + '. Check the fields and save again.')));
    }
    out.push(schemaForm(tool.input_schema || {}, p.args, s, i));
  }
  if (s.peer) out.push(peerNote(s.peer));
  return out;
}
function schemaForm(schema, args, s, i) {
  var props = schema.properties || {};
  var req = schema.required || [];
  var names = Object.keys(props);
  var wrap = h('div', { class: 'au-stack' });
  if (!names.length) { add(wrap, h('p', { class: 'au-dim au-small' }, 'This tool takes no arguments.')); return wrap; }
  names.forEach(function(n) {
    var sc = props[n] || {};
    var fid = 'au-ma-' + s.id + '-' + n.replace(/[^A-Za-z0-9_-]/g, '_');
    var v = args[n];
    var type = Array.isArray(sc.type) ? sc.type.filter(function(t) { return t !== 'null'; })[0] : sc.type;
    var ctl;
    if (Array.isArray(sc.enum)) {
      ctl = h('select', { class: 'au-in', id: fid, dataset: { f: fid }, on: { change: function() { if (this.value === '') delete args[n]; else args[n] = JSON.parse(this.value); changed(); } } },
        h('option', { value: '', selected: v === undefined }, 'Not set'),
        sc.enum.map(function(x) { return h('option', { value: JSON.stringify(x), selected: JSON.stringify(x) === JSON.stringify(v) }, String(x)); }));
    } else if (type === 'boolean') {
      ctl = h('select', { class: 'au-in', id: fid, dataset: { f: fid }, on: { change: function() { if (this.value === '') delete args[n]; else args[n] = this.value === 'true'; changed(); } } },
        h('option', { value: '', selected: v === undefined }, 'Not set'), h('option', { value: 'true', selected: v === true }, 'true'), h('option', { value: 'false', selected: v === false }, 'false'));
    } else if (type === 'string' || type === 'number' || type === 'integer') {
      ctl = h('input', { class: 'au-in' + (hasTpl(v) ? ' au-hastpl' : ''), id: fid, value: v == null ? '' : String(v), inputmode: type === 'string' ? null : 'decimal', dataset: { f: fid },
        on: { input: function() {
          var t = this.value;
          if (t === '') delete args[n];
          else if (type !== 'string' && !hasTpl(t) && !isNaN(Number(t))) args[n] = Number(t);
          else args[n] = t;
          this.classList.toggle('au-hastpl', hasTpl(t)); changed();
        } } });
      ctl = tplWrap(ctl, sourcesFor(i));
    } else {
      ctl = jsonArea(v, fid, function(val) { if (val === undefined) delete args[n]; else args[n] = val; changed(); }, { sources: sourcesFor(i), rows: 2 });
      if (v === undefined) ctl[0].querySelector('textarea').value = '';
    }
    add(wrap, h('div', { class: 'au-field' },
      h('label', { class: 'au-lbl au-lbl-param', for: fid }, sc.title || n, req.indexOf(n) !== -1 ? h('span', { class: 'au-lbl-req' }, 'required') : h('span', { class: 'au-lbl-opt' }, 'optional'), key('args.' + n, sc.title || n)),
      ctl, sc.description ? h('div', { class: 'au-hint' }, sc.description) : null));
  });
  return wrap;
}

// ---- condition
function conditionForm(s, i) {
  return field('Continue only if', 'when', textField(s, 'when', 'au-c-' + s.id, { sources: sourcesFor(i), placeholder: '{{steps.s1.ok}}' }), 'au-c-' + s.id,
    'The run stops here (as OK) when this is false, 0, null, empty or "false"; anything else continues.');
}

// ---------------------------------------------------------------- dialogs

// Forms open in the kit's popover or drawer (DESIGN.md §X.12): up to ~4
// fields, a popover under the button you clicked (o.kind 'pop', o.anchor);
// a longer form or a whole record, the 420 px drawer below the header,
// non-modal. Both are a sheet on phones. Title in sentence case, ✕, Escape;
// the footer is the kit's, with this form's error and status on its left and
// Cancel then the main button on its right. Show details is the header's one
// switch (Alex's answer 4 A): no switch of their own.
var DIALOGS = [];
function openDialog(o) {
  var err = h('div', { class: 'au-dlg-err', role: 'alert', hidden: true });
  var status = h('div', { class: 'au-dlg-status', 'aria-live': 'polite' }, o.status || '');
  var btns = h('div', { class: 'au-dlg-btns' });
  var body = h('div', { class: 'au-dlg' + (o.cls ? ' ' + o.cls : '') }, o.sub ? h('p', { class: 'au-dlg-sub', title: o.sub }, o.sub) : null, o.body);
  var handle = null;
  var d = {
    card: body, body: body, buttons: btns,
    setStatus: function(t) { status.textContent = t || ''; },
    setError: function(t) { err.textContent = t || ''; err.hidden = !t; },
    close: function() { if (handle) handle.close(); }
  };
  (o.buttons || []).forEach(function(b) {
    var el = btn(b.label, b.cls, function() { b.run(d, el); });
    if (b.cancel) el.addEventListener('click', function() { d.close(); });
    add(btns, el);
  });
  var active = document.activeElement;
  var anchor = o.kind === 'pop' ? (o.anchor || (active && active.tagName === 'BUTTON' ? active : null)) : null;
  var opts = { title: o.title, body: body, from: o.from || null, foot: [{ label: 'Close' }], onClose: function() {
    DIALOGS = DIALOGS.filter(function(x) { return x !== d; });
    if (o.onClose) o.onClose();
  } };
  handle = anchor ? UI.pop(anchor, opts) : UI.drawer(opts);
  if (!handle) return d;   // its button again: the kit closed it
  handle.el.classList.add('au-dlgwrap');
  var foot = handle.el.querySelector('.nb-foot');
  clear(foot);
  foot.classList.add('au-dlg-foot');
  add(foot, err, status, btns);
  DIALOGS.push(d);
  var first = o.focus ? body.querySelector(o.focus) : body.querySelector('input:not([disabled]), select:not([disabled]), textarea:not([disabled])');
  if (first) first.focus();
  return d;
}

// "Running a command that needs admin rights": the safe ways, from
// docs/scripts.md ("Privileged commands, safely"), shown in the page because
// the repo's docs aren't served by Newbound.
function adminRightsDialog() {
  function p(t) { return h('p', { class: 'au-doc-p' }, t); }
  function code(t) { return h('pre', { class: 'au-code au-doc-code' }, t); }
  openDialog({ title: 'Commands that need admin rights', sub: 'docs/scripts.md · Privileged commands, safely',
    body: h('div', { class: 'au-doc' },
      p('Allow one exact command, never a shell, an editor, a wildcard or a script the Newbound user can change: each of those gives full root.'),
      h('div', { class: 'au-dlg-sec-t' }, 'sudo (Linux, macOS, Pi)'),
      p('As an administrator, run sudo visudo -f /etc/sudoers.d/newbound and add one line per command, with its full path (command -v shows it):'),
      code('newbound ALL=(root) NOPASSWD: /usr/bin/systemctl restart nginx.service'),
      p('The step then runs it with -n, so it fails at once instead of asking for a password:'),
      code('sudo -n /usr/bin/systemctl restart nginx.service'),
      p('On NixOS, put the rule in configuration.nix (security.sudo.extraRules) instead.'),
      h('div', { class: 'au-dlg-sec-t' }, 'polkit (Linux, systemd units)'),
      p('A rule in /etc/polkit-1/rules.d/50-newbound.rules can let the Newbound user restart one service; the step then runs systemctl restart nginx.service.'),
      h('div', { class: 'au-dlg-sec-t' }, 'Windows'),
      p('An administrator creates a scheduled task that does the one privileged action ("Run with highest privileges") and lets the Newbound user run it; the step runs schtasks /Run /TN "Newbound\\Restart nginx". A UAC prompt can’t appear for a step.')),
    buttons: [{ label: 'Close', cls: 'au-outline', cancel: true, run: function() {} }] });
}

// ---------------------------------------------------------------- Runs tab (U4)

var RUNS = { rows: [], next: null, filter: { automation: '', status: '' }, loading: false };
var RUNS_PAGE = 50;
function loadRuns(more, cb) {
  if (RUNS.loading) return;
  RUNS.loading = true;
  call('runs', 'list', { automation: RUNS.filter.automation || null, status: RUNS.filter.status || null, limit: RUNS_PAGE, before: more ? RUNS.next : null }, function(r) {
    RUNS.loading = false;
    var e = fail(r);
    if (e) { if (cb) cb(e); return; }
    RUNS.rows = more ? RUNS.rows.concat(r.data || []) : (r.data || []);
    RUNS.next = r.next_before || null;
    if (cb) cb(null);
  });
}
function showRuns(r) {
  var view = tabView('runs');
  var wait = null;
  if (!RUNS.rows.length) { clear(view); wait = UI.loading(view, 'Loading runs…', { retry: function() { showRuns(r); } }); }
  ensureList(function() {
    loadRuns(false, function(e) {
      if (wait) wait.done();
      if (STATE.route.tab !== 'runs') return;
      if (e) {
        clear(view);
        UI.state(view, { kind: 'error', text: 'Couldn’t load the runs.', help: 'Something went wrong on this device. Try again; if it keeps happening, the details help.',
          retry: function() { showRuns(r); }, details: [{ title: 'Command', value: 'automations.runs.list' }, { title: 'Answer', value: e }, { title: 'Time', value: UI.when(Date.now()) }] });
        return;
      }
      renderRuns();
      if (r && r.run) openRun(r.run, true);
    });
  });
}
function runName(row) { return row.name || ((STATE.list || []).filter(function(a) { return a.id === row.automation; })[0] || {}).name || row.automation; }
// Who ran it (AUT-1 D7 a + c): "you", a person's name or a device's name; a
// run nobody pressed (a schedule, an event) says "—". The column shows only
// once someone else has run one.
function byText(r) { return r.by_me ? 'you' : r.by_name || '—'; }
function byOthers(rows) { return rows.some(function(r) { return !r.by_me && (r.by_kind === 'person' || r.by_kind === 'peer'); }); }
function renderRuns() {
  var view = clear(tabView('runs'));
  var n = RUNS.rows.length;
  var head = sectionHead('Runs', n + (RUNS.next ? '+' : ''), 'Every run of every automation, newest first. The newest 200 of each automation are kept.',
    { key: 'runs', placeholder: 'Search runs', onInput: function() { fillRuns(); } });
  add(view, head);
  var autos = (STATE.list || []).slice().sort(function(a, b) { return String(a.name).toLowerCase() < String(b.name).toLowerCase() ? -1 : 1; });
  add(view, h('div', { class: 'au-filters' },
    h('select', { class: 'au-in', 'aria-label': 'Automation', on: { change: function() { RUNS.filter.automation = this.value; showRuns(); } } },
      h('option', { value: '', selected: !RUNS.filter.automation }, 'All automations'),
      autos.map(function(a) { return h('option', { value: a.id, selected: a.id === RUNS.filter.automation }, a.name || a.id); })),
    h('select', { class: 'au-in au-f2', 'aria-label': 'Status', on: { change: function() { RUNS.filter.status = this.value; showRuns(); } } },
      [['', 'Any status'], ['ok', 'OK'], ['failed', 'Failed'], ['running', 'Running'], ['queued', 'Queued'], ['skipped', 'Skipped'], ['cancelled', 'Canceled']]
        .map(function(o) { return h('option', { value: o[0], selected: o[0] === RUNS.filter.status }, o[1]); }))));
  var body = h('div', { class: 'au-listbody' });
  add(view, body);
  function fillRuns() {
    clear(body);
    if (!n) {
      if (RUNS.filter.automation || RUNS.filter.status) UI.state(body, { kind: 'nomatch', text: 'No runs match.', action: { label: 'Show every run', onClick: function() { RUNS.filter = { automation: '', status: '' }; showRuns(); } } });
      else UI.state(body, { kind: 'empty', text: 'No runs yet.', help: 'They appear here when an automation runs.' });
      return;
    }
    var q = FIND.runs;
    var rows = RUNS.rows.filter(function(r) { return matches(runName(r), q); });
    if (!rows.length) {
      UI.state(body, { kind: 'nomatch', text: 'No runs match “' + q.trim() + '”.', action: { label: 'Clear search', onClick: function() { if (head.pagefind) head.pagefind.clear(true); } } });
      return;
    }
    var by = byOthers(rows);
    var table = h('div', { class: 'au-table au-rlist' + (by ? ' au-has-by' : ''), role: 'table', 'aria-label': 'Runs' },
      h('div', { class: 'au-thead', role: 'row' }, h('span', { role: 'columnheader' }, 'Status'), h('span', { role: 'columnheader' }, 'Automation'), h('span', { role: 'columnheader', class: 'au-c-kind' }, 'Trigger',
          info({ name: 'Trigger', text: ['How the run started: run (a Run button), run · example, run up to N, or the trigger that started it.'], details: [{ title: 'Read from', value: 'runs.list label' }] })),
        h('span', { role: 'columnheader', class: 'au-c-start' }, 'Started'), h('span', { role: 'columnheader', class: 'au-c-dur' }, 'Duration'), by ? h('span', { role: 'columnheader', class: 'au-c-by' }, 'By') : null));
    var now = Date.now();
    var open = PANEL && PANEL.id;
    rows.forEach(function(r) {
      var dur = r.finished ? r.finished - r.started : (r.status === 'running' ? now - r.started : null);
      var row = h('div', { class: 'au-row' + (r.id === open ? ' au-sel' : ''), role: 'row', tabindex: '0', dataset: { run: r.id }, 'aria-label': runName(r) + ', ' + (STATUS[r.status] || [r.status])[0] },
        h('div', { class: 'au-cell au-c-st' }, chip(r.status)),
        nameKey('au-cell au-c-name au-name', runName(r), r.id, null, 'Run ID'),
        h('div', { class: 'au-cell au-c-kind au-ell', title: r.label || r.trigger_kind || '' }, r.label || r.trigger_kind || ''),
        h('div', { class: 'au-cell au-c-start', title: absTime(r.started) }, relTime(r.started, now)),
        h('div', { class: 'au-cell au-c-dur' }, dur == null ? '—' : duration(dur)),
        by ? h('div', { class: 'au-cell au-c-by au-ell', title: r.by || '' }, byText(r)) : null);
      rowKeys(row, function() { go('#runs/' + r.id); });
      add(table, row);
    });
    add(body, table);
    if (RUNS.next) add(body, h('div', { class: 'au-more-row' }, btn('Load more', 'au-outline', function() {
      var b = this; b.disabled = true;
      errAfter(b.parentNode, null);
      loadRuns(true, function(e) { if (e) { b.disabled = false; errAfter(b.parentNode, 'Couldn’t load more runs: ' + e); return; } renderRuns(); });
    })));
  }
  fillRuns();
}

// ---------------------------------------------------------------- run detail

// A run opens in the kit's 420 px drawer below the header (DESIGN.md §X.12,
// Alex's answer 5 A): non-modal, so the list beside it still works, and a
// sheet on phones. The run you opened is marked in the list.
var PANEL = null;
function markRuns() { ROOT.querySelectorAll('.au-rlist .au-row').forEach(function(r) { r.classList.toggle('au-sel', !!PANEL && r.dataset.run === PANEL.id); }); }
function openRun(id, fromRoute) {
  if (!fromRoute && STATE.route.tab === 'runs') { go('#runs/' + id); return; }
  closeRunPanel(true);
  var side = h('div', { class: 'au-rd' }, h('div', { class: 'au-rd-body' }));
  var p = PANEL = { id: id, side: side, open: {}, run: null, opener: document.activeElement, tails: {} };
  var d = UI.drawer({ title: 'Run', body: side, from: p.opener, onClose: function() {
    if (PANEL !== p) return;   // closed on purpose, or another run took its place
    PANEL = null;
    markRuns();
    if (STATE.route.tab === 'runs' && STATE.route.run) go('#runs');
  } });
  if (!d) { PANEL = null; return; }
  p.drawer = d;
  p.title = d.el.querySelector('h2');
  d.el.classList.add('au-rdwrap');
  UI.loading(side.firstChild, 'Loading the run…');
  markRuns();
  fetchRun(true);
}
function closeRunPanel(quiet) {
  if (!PANEL) return;
  var p = PANEL; PANEL = null;
  if (p.drawer) p.drawer.close();
  markRuns();
  if (quiet) return;
  if (STATE.route.tab === 'runs' && STATE.route.run) { ignoreHash = false; go('#runs'); }
}
function fetchRun(first) {
  if (!PANEL) return;
  var id = PANEL.id;
  call('runs', 'get', { run: id }, function(r) {
    if (!PANEL || PANEL.id !== id) return;
    var e = fail(r);
    if (e) {
      clear(PANEL.side);
      var box = h('div', { class: 'au-rd-body' });
      add(PANEL.side, box);
      UI.state(box, { kind: 'error', text: 'Couldn’t load this run.', help: 'It may have been deleted, or something went wrong on this device.',
        retry: function() { fetchRun(first); }, details: [{ title: 'Command', value: 'automations.runs.get' }, { title: 'Answer', value: e }, { title: 'Run ID', value: id }] });
      return;
    }
    var run = r.data;
    if (first) (run.steps || []).forEach(function(s) { if (s.status === 'failed' || s.status === 'running') PANEL.open[s.id] = true; });
    PANEL.run = run;
    renderRun();
  });
}
function runHead(run) {
  var acts = h('div', { class: 'au-rd-acts' });
  if (run && (run.status === 'running' || run.status === 'queued')) add(acts, btn('Cancel run', 'au-outline', function() {
    var b = this; b.disabled = true;
    if (PANEL) PANEL.actErr = null;
    call('engine', 'cancel', { run: run.id }, function(r) {
      b.disabled = false; var e = fail(r);
      if (e) { if (PANEL) { PANEL.actErr = 'Couldn’t cancel it: ' + e; renderRun(); } return; }
      toast('Canceling after the current step.'); fetchRun();
    });
  }, 'stop'));
  else if (run) add(acts, btn('Retry', 'au-outline', function() {
    var b = this; b.disabled = true;
    if (PANEL) PANEL.actErr = null;
    call('runs', 'retry', { run: run.id }, function(r) {
      b.disabled = false;
      var e = fail(r); if (e) { if (PANEL) { PANEL.actErr = 'Couldn’t run it again: ' + e; renderRun(); } return; }
      toast((run.name || 'The run') + ' started again.');
      if (r.data && r.data.id) openRun(r.data.id, STATE.route.tab !== 'runs' ? true : false);
    });
  }, 'refresh'));
  var tk = run ? labelText(run) : '';
  var who = run ? (run.by_me ? 'you' : run.by_name || '') : '';
  var head = h('div', { class: 'au-rd-head' },
    h('div', { class: 'au-rd-title' },
      run ? h('div', { class: 'au-rd-sub' }, tk + (who ? ' · by ' + who : ''),
        info({ name: 'This run', text: 'How it started and who started it.', details: [{ title: 'Run ID', value: run.id }]
          .concat(run.by ? [{ title: 'Started by (login)', value: run.by }] : []).concat(run.label ? [{ title: 'Label', value: run.label }] : []) })) : null),
    acts);
  // Cancel run or Retry that failed: why, under them (until the next try)
  return PANEL && PANEL.actErr ? [head, h('p', { class: 'au-err au-rd-err', role: 'alert' }, PANEL.actErr)] : head;
}
// How a run started (AUT-1 D4), from runs.get's label: "Run",
// "Run · example", "Run up to step 2"; runs nobody pressed keep their kind.
function byButton(t) { return !!t && (t.by_button || t.test || t.kind === 'manual'); }
function labelText(run) {
  var l = run.label || (run.trigger ? run.trigger.kind : '') || '';
  l = l.replace(/^run up to (\d+)/, 'run up to step $1');
  return l.charAt(0).toUpperCase() + l.slice(1);
}
function triggerText(t, run) {
  if (!t) return '';
  if (byButton(t)) return labelText(run || { trigger: t });
  var s = { schedule: 'Schedule', event: 'Event', webhook: 'Webhook' }[t.kind] || t.kind;
  if (t.kind === 'event' && t.app) s += ' · ' + t.app + ' ' + t.event;
  if (t.kind === 'webhook' && t.method) s += ' · ' + t.method;
  if (t.kind === 'schedule' && t.at) s += ' · ' + dayTime(t.at);
  return s;
}
function renderRun() {
  var p = PANEL, run = p.run;
  var scroller = p.drawer.body;
  var keepScroll = scroller.scrollTop;
  // live updates redraw the panel: keep the keyboard focus where it was
  var a = document.activeElement, refocus = null;
  if (a && p.side.contains(a) && a.getAttribute('aria-label')) refocus = '[aria-label="' + CSS.escape(a.getAttribute('aria-label')) + '"]';
  clear(p.side);
  if (p.title) p.title.textContent = run.name || 'Run';
  var now = Date.now();
  var failed = (run.steps || []).filter(function(s) { return s.status === 'failed'; })[0];
  var facts = h('dl', { class: 'au-facts' },
    h('dt', null, 'Status'), h('dd', null, chip(run.status)),
    h('dt', null, 'Started'), h('dd', { title: absTime(run.started) }, dayClock(run.started, now), ' ', h('span', { class: 'au-dim' }, '(' + relTime(run.started, now) + ')')),
    h('dt', null, 'Duration'), h('dd', null, run.finished ? duration(run.finished - run.started) : run.status === 'running' ? duration(now - run.started) + ' so far' : '—'),
    h('dt', null, 'Trigger'), h('dd', null, triggerText(run.trigger, run)),
    run.retry_of ? [h('dt', null, 'Retry of'), h('dd', null, h('a', { class: 'au-link', href: '#runs/' + run.retry_of, on: { click: function(e) { e.preventDefault(); openRun(run.retry_of, STATE.route.tab !== 'runs'); } } }, run.retry_of))] : null,
    run.note ? [h('dt', null, 'Note'), h('dd', null, run.note)] : null,
    run.error ? [h('dt', null, 'Error'), h('dd', { class: 'au-errline' }, run.error, failed ? key('steps.' + failed.id + '.error', 'Error', 'Refer to it as', 'Where this error is in the run, for a later step or the JSON.') : null)] : null);
  var tl = h('ol', { class: 'au-tl' });
  (run.steps || []).forEach(function(s, i) { add(tl, timelineItem(s, i)); });
  add(p.side, runHead(run), h('div', { class: 'au-rd-body' }, facts, h('div', { class: 'au-sec-lbl nb-mlabel' }, 'Steps'), tl));
  scroller.scrollTop = keepScroll;
  if (refocus) { var f = p.side.querySelector(refocus); if (f) f.focus({ preventScroll: true }); }
}
var TLICON = { ok: 'check', failed: 'close', skipped: null, cancelled: 'stop', pending: null, running: null };
function timelineItem(s, i) {
  var open = !!PANEL.open[s.id];
  var icon = h('span', { class: 'au-tlic au-' + (s.status === 'ok' ? 'ok' : s.status === 'failed' ? 'failed' : s.status === 'running' ? 'running' : 'skipped'), title: (STATUS[s.status] || [s.status])[0] },
    s.status === 'running' ? h('span', { class: 'au-spin', 'aria-hidden': 'true' }) : TLICON[s.status] ? ic(TLICON[s.status]) : null);
  var meta = [s.kind, s.kind === 'condition' ? null : peerName(s.peer)];
  if (s.attempt > 1) meta.push('attempt ' + s.attempt);
  if (s.status === 'skipped' || s.status === 'pending') meta.push(s.status === 'pending' ? 'not run yet' : 'not run');
  var has = s.input != null || s.output != null || s.error || PANEL.tails[s.id];
  var toggle = has ? h('button', { type: 'button', class: 'au-btn au-iconbtn au-btn-sm', 'aria-expanded': open ? 'true' : 'false',
    'aria-label': (open ? 'Hide' : 'Show') + ' step ' + (i + 1), on: { click: function() { PANEL.open[s.id] = !open; renderRun(); } } }, ic(open ? 'up' : 'chev'))
    : h('button', { type: 'button', class: 'au-btn au-iconbtn au-btn-sm', disabled: true, 'aria-hidden': 'true', tabindex: '-1' });
  var li = h('li', { class: 'au-tli' }, icon,
    h('span', { class: 'au-tln' }, h('b', null, s.name || KIND[s.kind] && KIND[s.kind].label || s.id), key(s.id, s.name || s.id, 'Step ID', 'The step’s ID in the automation and in this run.'),
      h('span', { class: 'au-tlm' }, meta.filter(Boolean).join(' · '))),
    h('span', { class: 'au-tlms' }, s.status === 'skipped' || s.status === 'pending' ? '—' : duration(s.ms), toggle));
  if (open && has) {
    var x = h('div', { class: 'au-tlx' });
    if (s.error) add(x, h('div', { class: 'au-errblk' }, s.error));
    if (s.input != null) add(x, codeBlock('Input', s.input, null));
    if (PANEL.tails[s.id] && s.status === 'running') add(x, codeBlock('Live output', PANEL.tails[s.id], null, true));
    if (s.output != null) add(x, codeBlock('Output', s.output, 'steps.' + s.id + '.output'));
    if (s.kind === 'script' && s.status !== 'pending') add(x, logBlock(s));
    add(li, x);
  }
  return li;
}
var SHOW_MAX = 100000;
function codeBlock(label, value, k, live) {
  var text = typeof value === 'string' ? value : JSON.stringify(value, null, 2);
  var shown = text.length > SHOW_MAX ? text.slice(0, SHOW_MAX) : text;
  var pre = h('pre', { class: 'au-code', tabindex: '0', 'aria-label': label }, shown);
  return h('div', { class: 'au-blk' },
    h('div', { class: 'au-blk-h' }, h('span', { class: 'au-lbl' }, label, k ? key(k, label, 'In the run as', 'Where this is in the run, for a later step or the JSON.') : null),
      live ? null : btn('Copy', 'au-btn-sm', function() { copyText(text); }, 'copy')),
    pre,
    text.length > SHOW_MAX ? h('p', { class: 'nb-help au-show' }, 'Showing the first ' + Math.round(SHOW_MAX / 1000) + ' KB of ' + Math.round(text.length / 1000) + ' KB; Copy takes all of it.') : null);
}
function copyText(text) {
  var done = function() { toast('Copied.'); };
  if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(text).then(done, function() { fallbackCopy(text); done(); });
  else { fallbackCopy(text); done(); }
}

// The full log of a script step (runs.log), paged, in the run's drawer
// (only one drawer is open at a time, DESIGN.md §X.12). Long lines wrap.
function logBlock(s) {
  var L = PANEL.logs && PANEL.logs[s.id];
  if (!L) return btn('Full log', 'au-outline au-loglink', function() { PANEL.logs = PANEL.logs || {}; PANEL.logs[s.id] = { text: '', offset: 0 }; logPage(s); }, 'file');
  var box = h('div', { class: 'au-blk au-logblk' },
    h('div', { class: 'au-blk-h' }, h('span', { class: 'nb-label' }, 'Full log'),
      L.size != null ? h('span', { class: 'au-dim au-small' }, Math.round(L.offset / 1024) + ' of ' + Math.round(L.size / 1024) + ' KB') : null,
      btn('Copy', 'au-outline', function() { copyText(L.text); }, 'copy')),
    h('pre', { class: 'au-code au-logpre', tabindex: '0', 'aria-label': 'Full log of ' + (s.name || s.id) }, L.text || (L.loading ? '' : 'The log is empty.')),
    L.err ? h('p', { class: 'nb-help nb-err', role: 'alert' }, L.err) : null,
    L.eof ? null : btn(L.loading ? 'Loading…' : 'Load more', 'au-outline', function() { logPage(s); }));
  return box;
}
function logPage(s) {
  var p = PANEL, L = p && p.logs && p.logs[s.id];
  if (!L || L.loading) return;
  L.loading = true; L.err = null;
  renderRun();
  call('runs', 'log', { run: p.run.id, step: s.id, offset: L.offset, limit: 262144 }, function(r) {
    L.loading = false;
    var e = fail(r);
    if (e) L.err = e;
    else {
      var dd = r.data || {};
      L.text += dd.text || '';
      L.offset = dd.next_offset || L.offset;
      L.eof = !!dd.eof;
      L.size = dd.size;
    }
    if (PANEL === p) renderRun();
  });
}

// ---------------------------------------------------------------- live updates

function onRunEvent(d) {
  if (!d) return;
  if (STATE.route.tab === 'automations' && !STATE.route.view) debounce('list', showList, 400);
  if (STATE.route.tab === 'runs') debounce('runs', function() {
    var n = Math.max(RUNS_PAGE, RUNS.rows.length);
    call('runs', 'list', { automation: RUNS.filter.automation || null, status: RUNS.filter.status || null, limit: n, before: null }, function(r) {
      if (fail(r) || STATE.route.tab !== 'runs') return;
      RUNS.rows = r.data || []; RUNS.next = r.next_before || null;
      var scroller = ROOT.querySelector('.au-scroll'), top = scroller.scrollTop;
      renderRuns(); scroller.scrollTop = top;
    });
  }, 400);
  if (PANEL && d.run === PANEL.id) debounce('panel', function() { fetchRun(); }, 150);
}
function onStepOutput(d) {
  if (!PANEL || !d || d.run !== PANEL.id) return;
  PANEL.tails[d.step] = d.tail || '';
  var li = null;
  if (PANEL.open[d.step] === undefined) PANEL.open[d.step] = true;
  debounce('tail', function() { if (PANEL && PANEL.run) renderRun(); }, 200);
}
// Running durations tick while something is running.
setInterval(function() {
  if (PANEL && PANEL.run && PANEL.run.status === 'running') renderRun();
}, 1000);

// ---------------------------------------------------------------- Run

// Run (AUT-1): every button that runs says Run, and the steps run for real.
// Only the start can be pretend: webhook and event automations ask for an
// example first, in a drawer (R4). Before steps that do real things run, a
// heads-up lists them (R3). From the editor, the changes are saved first.
function saveThen(f) {
  if (!EDIT) return;
  if (EDIT.dirty() || !EDIT.routeId) {
    // what to fix shows in place: the blanks, or the problems box ("…then run it again.")
    saveAutomation(false, function(ok) { if (ok) f(EDIT.routeId); }, 'run');
    return;
  }
  f(EDIT.routeId);
}
function runFromEditor(anchor) {
  if (!EDIT) return;
  var rec = EDIT.rec, kind = (rec.trigger || {}).kind;
  if (!needsExample(kind)) {
    headsUp(anchor, rec, null, function() { saveThen(function(id) { startWatched(id, null); }); }, { footer: 'Your changes are saved first.' });
    return;
  }
  var open = function(example, from) {
    exampleDrawer({ kind: kind, example: example, from: from, name: rec.name || 'Untitled automation', rec: rec, anchor: anchor,
      status: 'Your changes are saved first.', onRun: function(v) { saveThen(function(id) { startWatched(id, v); }); } });
  };
  if (EDIT.routeId) lastTrigger(EDIT.routeId, kind, open); else open(blankExample(kind), null);
}
function blankExample(kind) { return kind === 'webhook' ? { method: 'POST', body: {}, query: {}, headers: {} } : {}; }
// The example from the last real run with this trigger: cb(example, {id, started}).
function lastTrigger(id, kind, cb) {
  call('runs', 'list', { automation: id, status: null, limit: 25, before: null }, function(r) {
    var hit = !fail(r) && (r.data || []).filter(function(x) { return x.trigger_kind === kind && !x.by_button; })[0];
    if (!hit) hit = !fail(r) && (r.data || []).filter(function(x) { return x.trigger_kind === kind; })[0];
    if (!hit) { cb(blankExample(kind), null); return; }
    call('runs', 'get', { run: hit.id }, function(g) {
      if (fail(g)) { cb(blankExample(kind), null); return; }
      var t = g.data.trigger || {};
      cb(kind === 'webhook' ? { method: t.method || 'POST', body: t.body == null ? {} : t.body, query: t.query || {}, headers: t.headers || {} } : (t.data || {}),
        { id: hit.id, started: hit.started });
    });
  });
}

// ---- R3, the heads-up (D5)

// The steps that can change something or reach someone, wherever they run.
// Not listed: GET and HEAD requests, the built-in checks (a site is up, disk
// space, a machine is online) and Only if steps. Command, script and MCP
// steps are always listed: nothing tells what's inside them.
var CHECKS = { check_site: 'only checks a site', disks: 'only reads disk space', peer_online: 'only checks a machine' };
function realOf(s) {
  var p = s.params || {}, where = peerName(s.peer);
  if (s.kind === 'condition') return { why: 'only decides' };
  if (s.kind === 'http') {
    var m = String(p.method || 'GET').toUpperCase();
    if (m === 'GET' || m === 'HEAD') return { why: 'only fetches' };
    return { real: 'Sends ' + m + ' to ' + (hostOf(p.url || '') || 'a web address') };
  }
  if (s.kind === 'command') {
    if (p.lib === 'automations' && p.ctl === 'actions' && CHECKS[p.cmd]) return { why: CHECKS[p.cmd] };
    return { real: 'Runs ' + (p.cmd ? p.lib + '.' + p.ctl + '.' + p.cmd : 'a command') + ' on ' + where };
  }
  if (s.kind === 'script') return { real: 'Runs a script on ' + where };
  if (s.kind === 'mcp') return { real: 'Uses ' + (p.tool || 'a tool') + ' from ' + serverName(p.server) };
  return { real: (KIND[s.kind] && KIND[s.kind].label) || s.kind };
}
function realLines(steps, upTo) {
  var out = { real: [], skipped: [] };
  var end = upTo ? steps.map(function(x) { return x.id; }).indexOf(upTo) : steps.length - 1;
  steps.slice(0, end < 0 ? steps.length : end + 1).forEach(function(s, i) {
    var r = realOf(s);
    if (r.real) out.real.push({ n: i + 1, s: s, text: r.real });
    else out.skipped.push('step ' + (i + 1) + ' (' + r.why + ')');
  });
  return out;
}
function realList(lines, changed) {
  return h('ul', { class: 'au-real' }, lines.map(function(l) {
    return h('li', null, h('span', { class: 'au-sn' }, String(l.n)),
      h('span', null, h('b', null, l.s.name || (KIND[l.s.kind] && KIND[l.s.kind].label) || l.s.id), ': ', l.text,
        changed && changed.indexOf(l.s.id) !== -1 ? h('span', { class: 'nb-pill au-changed' }, 'changed') : null));
  }));
}
// "Don't ask again" is per automation, kept per browser as the listed steps'
// fingerprints; a listed step that changes asks again, marked "changed".
var ASK_KEY = 'au.ask.';
function stepPrint(s) { return JSON.stringify([s.id, s.kind, s.peer || null, s.params || {}]); }
function askRead(id) { try { return id ? JSON.parse(window.localStorage.getItem(ASK_KEY + id) || 'null') : null; } catch (e) { return null; } }
function askWrite(id, steps) {
  if (!id) return;
  var m = askRead(id) || {};
  steps.forEach(function(s) { m[s.id] = stepPrint(s); });
  try { window.localStorage.setItem(ASK_KEY + id, JSON.stringify(m)); } catch (e) {}
}
// headsUp(button, record, upTo, run, {title, footer, from}): asks before
// listed steps run; runs at once when there are none, or when "Don't ask
// again" holds for all of them.
function headsUp(anchor, rec, upTo, onGo, o) {
  o = o || {};
  if (!rec) { onGo(); return; }
  var lines = realLines(rec.steps || [], upTo);
  if (!lines.real.length) { onGo(); return; }
  var id = rec.id || (EDIT && EDIT.rec === rec ? EDIT.routeId : null);
  var stored = askRead(id);
  var changed = stored ? lines.real.filter(function(l) { return stored[l.s.id] !== stepPrint(l.s); }).map(function(l) { return l.s.id; }) : [];
  if (stored && !changed.length) { onGo(); return; }
  var ck = UI.check({ label: 'Don’t ask again for this automation' });
  var n = lines.real.length;
  var lead = h('p', { class: 'nb-help au-hu-lead' }, n === 1 ? 'This step does something real:' : 'These steps do real things:',
    info({ name: 'The heads-up', text: ['It lists the steps that can change something or reach someone. Steps that only look or fetch aren’t listed.']
      .concat(lines.skipped.length ? ['Not listed: ' + lines.skipped.join(', ') + '.'] : []) }));
  var firstChanged = changed.length ? lines.real.filter(function(l) { return l.s.id === changed[0]; })[0] : null;
  var body = h('div', { class: 'au-hu' },
    firstChanged ? h('p', { class: 'au-warn' }, h('span', { 'aria-hidden': 'true' }, '⚠ '), 'Step ' + firstChanged.n + ' changed since you checked “Don’t ask again”.') : null,
    lead, realList(lines.real, changed), o.from || null, id ? ck : null, h('p', { class: 'au-saved' }, o.footer || ''));
  var hp = UI.pop(anchor, { title: o.title || 'Before it runs', body: body, foot: [{ label: 'Cancel', kind: 'secondary' },
    { label: 'Run', kind: 'main', onClick: function(close) {
      if (ck.input.checked) askWrite(id, lines.real.map(function(l) { return l.s; }));
      close();
      onGo();
    } }] });
  if (hp) hp.el.classList.add('au-hupop');
}

// ---- R4, the example (D2): a drawer, since it lists the real steps too

// exampleDrawer({kind, example, from, name, rec, upTo, status, onRun}). The
// example shows as fields (its top-level values) or as JSON (Alex's answer
// Q1: a Fields · JSON switch in the drawer). "Then, for real" lists the steps
// that do real things.
function exampleDrawer(o) {
  var hook = o.kind === 'webhook';
  var ex = deep(o.example) || {};
  if (hook && (!ex.body || typeof ex.body !== 'object' || Array.isArray(ex.body))) ex.body = ex.body == null ? {} : ex.body;
  var mode = 'fields';
  var holder = h('div', { class: 'au-ex-in' });
  var err = h('p', { class: 'au-err nb-help nb-err', role: 'alert', hidden: true });
  var ta = null;
  function target() { return hook ? ex.body : ex; }
  function scalar(v) { return v == null || typeof v !== 'object'; }
  function asType(old, text) {
    if (typeof old === 'number' && text.trim() !== '' && !isNaN(+text)) return +text;
    if (typeof old === 'boolean' && (text === 'true' || text === 'false')) return text === 'true';
    if (old === null && text === '') return null;
    return text;
  }
  function draw() {
    clear(holder);
    err.hidden = true;
    var fromLine = o.from ? 'Filled in from the last real one, ' + relTime(o.from.started).replace(/^Yesterday/, 'yesterday') + '.' : 'There’s no real one yet. Fill it in.';
    if (mode === 'json') {
      ta = codeArea(JSON.stringify(ex, null, 2), 'au-sample', function() { err.hidden = true; ta.classList.remove('au-bad'); }, { rows: 9 });
      ta.setAttribute('aria-label', (hook ? 'Example message' : 'Example event') + ' as JSON');
      add(holder, h('div', { class: 'nb-field' }, ta, h('p', { class: 'nb-help' }, fromLine)));
      return;
    }
    ta = null;
    var t = target();
    var keys = t && typeof t === 'object' && !Array.isArray(t) ? Object.keys(t) : [];
    var flat = keys.filter(function(k) { return scalar(t[k]); });
    if (!flat.length) add(holder, h('p', { class: 'nb-help' }, keys.length ? 'Its values are lists or objects. Change them in JSON.' : hook ? 'The message has no fields yet. Add them in JSON.' : 'The event has no fields yet. Add them in JSON.'));
    flat.forEach(function(k, i) {
      var fid = 'au-exf-' + i;
      var inp = h('input', { class: 'au-in', id: fid, value: t[k] == null ? '' : String(t[k]), on: { input: function() { t[k] = asType(t[k], inp.value); } } });
      add(holder, h('div', { class: 'nb-field' }, h('label', { class: 'nb-label au-mono', for: fid }, k), inp));
    });
    if (flat.length && flat.length < keys.length) add(holder, h('p', { class: 'nb-help' }, 'Values that are lists or objects are in JSON.'));
    add(holder, h('p', { class: 'nb-help' }, fromLine));
  }
  function readJSON() {
    var v;
    try { v = JSON.parse(ta.value || '{}'); } catch (x) { err.textContent = 'That isn’t valid JSON: ' + x.message; err.hidden = false; ta.classList.add('au-bad'); ta.focus(); return null; }
    if (!v || typeof v !== 'object' || Array.isArray(v)) { err.textContent = 'Give a JSON object, in { }.'; err.hidden = false; ta.classList.add('au-bad'); ta.focus(); return null; }
    return v;
  }
  var segEl = h('div', { class: 'au-seg au-seg-sm au-exseg', role: 'radiogroup', 'aria-label': 'Show the example as' });
  [['fields', 'Fields'], ['json', 'JSON']].forEach(function(m) {
    add(segEl, h('button', { type: 'button', role: 'radio', 'aria-checked': m[0] === mode ? 'true' : 'false', tabindex: m[0] === mode ? '0' : '-1', dataset: { m: m[0] }, on: { click: function() {
      if (m[0] === mode) return;
      if (mode === 'json') { var v = readJSON(); if (!v) return; ex = v; if (hook && (ex.body == null || typeof ex.body !== 'object')) ex.body = ex.body == null ? {} : ex.body; }
      mode = m[0];
      segEl.querySelectorAll('button').forEach(function(b) { var on = b.dataset.m === mode; b.setAttribute('aria-checked', on ? 'true' : 'false'); b.tabIndex = on ? 0 : -1; });
      draw();
    } } }, m[1]));
  });
  segEl.addEventListener('keydown', function(e) {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    e.preventDefault();
    var other = segEl.querySelector('[aria-checked="false"]');
    if (other) { other.click(); var on = segEl.querySelector('[aria-checked="true"]'); if (on) on.focus(); }
  });
  var lines = realLines((o.rec && o.rec.steps) || [], o.upTo || null);
  var exInfo = info({ name: hook ? 'Example message' : 'Example event',
    text: hook ? 'Pretend this call came in. Only the start is an example: the steps run for real.' : 'Pretend this event happened. Only the start is an example: the steps run for real.',
    details: [{ title: 'The steps read it as', value: hook ? '{{trigger.body}} · {{trigger.query}} · {{trigger.headers}} · {{trigger.method}}' : '{{trigger.data}}' }]
      .concat(o.from ? [{ title: 'Filled in from run', value: o.from.id }] : []) });
  var body = h('div', { class: 'au-ex' },
    h('p', { class: 'au-ex-intro' }, hook ? 'This automation starts when another program calls its web address. Pretend this came in:' : 'This automation starts on an event. Pretend this one happened:'),
    h('div', { class: 'au-exhead' }, h('span', { class: 'nb-mlabel' }, hook ? 'Example message' : 'Example event'), exInfo, segEl),
    holder, err,
    lines.real.length ? h('div', { class: 'au-ex-real' }, h('div', { class: 'nb-mlabel' }, 'Then, for real'), realList(lines.real)) : null);
  draw();
  openDialog({ title: 'Run with an example', sub: o.name, body: body, status: o.status, from: o.anchor || null,
    buttons: [{ label: 'Cancel', cls: 'au-outline', cancel: true, run: function() {} },
      { label: 'Run', cls: 'au-primary', run: function(dd) {
        var v = mode === 'json' ? readJSON() : ex;
        if (!v) return;
        dd.close();
        o.onRun(v);
      } }] });
}
function startWatched(id, example) {
  editorError(null);
  call('automations', 'run', { id: id, example: example, until: null, watching: true }, function(r) {
    var e = fail(r);
    if (e) { editorError('Couldn’t start it: ' + e); return; }
    if (EDIT) loadLastRunSoon(id);
    openRun(r.data.id, true);
  });
}
function loadLastRunSoon(id) { setTimeout(function() { if (EDIT && EDIT.routeId === id) loadLastRun(id); }, 3000); }

// ---------------------------------------------------------------- Credentials tab (U5)

var CRED_KINDS = [['token', 'Token'], ['password', 'Password'], ['header', 'Header'], ['oauth', 'OAuth'], ['other', 'Other']];
function kindLabel(k) { return (CRED_KINDS.filter(function(x) { return x[0] === k; })[0] || [k, k])[1]; }
function reloadVault(cb) {
  call('vault', 'list', {}, function(r) {
    var e = fail(r);
    if (!e) STATE.vault = r;
    if (cb) cb(e);
  });
}
function showCredentials() {
  var view = tabView('credentials');
  if (!STATE.vault) add(clear(view), h('p', { class: 'au-desc' }, 'Loading…'));
  reloadVault(function(e) {
    if (STATE.route.tab !== 'credentials') return;
    if (e) { clear(view); add(view, h('p', { class: 'au-err', role: 'alert' }, e)); return; }
    renderCredentials();
  });
}
function usedLabel(list) {
  var a = list.filter(function(u) { return u.automation; }).length, s = list.length - a;
  var parts = [];
  if (a) parts.push(a + (a === 1 ? ' automation' : ' automations'));
  if (s) parts.push(s + (s === 1 ? ' connection' : ' connections'));
  return parts.join(', ') || 'Not used';
}
function renderCredentials() {
  var view = clear(tabView('credentials'));
  var v = STATE.vault || {};
  var entries = (v.entries || []).slice().sort(function(a, b) { return a.name < b.name ? -1 : 1; });
  var store = { keychain: 'OS keychain', file: 'Key file', none: 'No key yet' }[v.key_store] || v.key_store || '';
  add(view, sectionHead('Credentials', entries.length,
    h('span', null, 'Secrets used by steps as ', h('code', null, '{{secret:name}}'), '. Values are encrypted on this machine and never shown again.'), null,
    store ? h('span', { class: 'nb-pill au-store', title: v.key_store_note || '', tabindex: v.key_store_note ? '0' : null, 'aria-label': 'Key store: ' + store + (v.key_store_note ? '. ' + v.key_store_note : '') }, ic('lock'), store) : null));
  if (!entries.length) {
    var es = h('div', { class: 'au-listbody' });
    add(view, es);
    UI.state(es, { kind: 'empty', text: 'No credentials yet.', help: 'Add one, then use it in a step as {{secret:name}}.',
      action: { label: 'Add credential', onClick: function() { credDialog(null, null, this); } } });
    return;
  }
  var table = h('div', { class: 'au-table au-clist', role: 'table', 'aria-label': 'Credentials' },
    h('div', { class: 'au-thead', role: 'row' }, h('span', null, 'Name'), h('span', { class: 'au-c-kind' }, 'Kind'), h('span', { class: 'au-c-note' }, 'Note'),
      h('span', null, 'Used by'), h('span', { class: 'au-c-upd' }, 'Updated'), h('span')));
  var now = Date.now();
  entries.forEach(function(c) {
    var used = c.used_by || [];
    var usedChip = h('span', { class: 'au-used' + (used.length ? '' : ' au-zero'), tabindex: used.length ? '0' : null, 'aria-haspopup': used.length ? 'true' : null }, usedLabel(used));
    var cell = h('div', { class: 'au-cell au-c-used' }, usedChip);
    if (used.length) usedPopover(cell, usedChip, used);
    var more = iconBtn('more', 'More: ' + c.name, function(e) {
      e.stopPropagation();
      openMenu(more, [
        { label: 'Replace value', run: function() { credDialog(c, null, more); } },
        { label: 'Delete credential…', danger: true, run: function() { deleteCred(c, row, more); } }
      ]);
    }, 'au-more');
    more.setAttribute('aria-haspopup', 'menu');
    var row;
    add(table, row = h('div', { class: 'au-row au-row-static', role: 'row' },
      h('div', { class: 'au-cell au-c-n au-ell', title: c.name }, c.name),
      h('div', { class: 'au-cell au-c-kind' }, kindLabel(c.kind)),
      c.note ? h('div', { class: 'au-cell au-c-note au-dim au-ell', title: c.note }, c.note) : h('div', { class: 'au-cell au-c-note au-none' }, '—'),
      cell,
      h('div', { class: 'au-cell au-c-upd au-dim', title: absTime(c.updated) + (c.by ? ' · by ' + c.by : '') }, relTime(c.updated, now).replace(/ ago$/, '')),
      more));
  });
  add(view, table);
}
// Hover or focus lists what uses a credential.
function usedPopover(cell, chip, used) {
  var pop = null;
  function show() {
    if (pop) return;
    pop = h('div', { class: 'au-pop au-usedpop', role: 'tooltip' }, h('div', { class: 'au-tplgrp' }, 'Used by'),
      used.map(function(u) {
        return u.automation
          ? h('a', { href: '#edit/' + u.automation }, u.name || u.automation, h('span', null, 'step ' + u.step))
          : h('a', { href: '#connections' }, u.name || u.server, h('span', null, u.field));
      }));
    pop.style.top = (chip.offsetTop + chip.offsetHeight + 6) + 'px';
    pop.style.left = chip.offsetLeft + 'px';
    cell.appendChild(pop);
    // near the right edge it moves left to stay inside the page (no sideways scroll)
    var room = ROOT.querySelector('.au-scroll').getBoundingClientRect().right - 8, over = pop.getBoundingClientRect().right - room;
    if (over > 0) pop.style.left = (chip.offsetLeft - over) + 'px';
  }
  function hide() { setTimeout(function() { if (pop && !cell.matches(':hover') && !cell.contains(document.activeElement)) { pop.remove(); pop = null; } }, 120); }
  cell.style.position = 'relative';
  cell.addEventListener('mouseenter', show); cell.addEventListener('mouseleave', hide);
  chip.addEventListener('focus', show); cell.addEventListener('focusout', hide);
  chip.addEventListener('keydown', function(e) { if (e.key === 'Escape' && pop) { e.stopPropagation(); pop.remove(); pop = null; } });
}

var NAME_RE = /^[a-z0-9_]{1,48}$/; // the vault's rule (vault::core::valid_name)
// Add a credential, or replace one's value (the name stays).
function credDialog(c, after, anchor, inline) {
  var replacing = !!c;
  var nameIn = h('input', { class: 'au-in au-mono', id: 'au-cr-name', value: c ? c.name : '', maxlength: '48', autocomplete: 'off', spellcheck: 'false', disabled: replacing });
  var nameHint = h('p', { class: 'nb-help au-rule' }, 'Lowercase letters, digits and _, up to 48. Steps use it as ', h('code', null, '{{secret:' + (c ? c.name : 'name') + '}}'), '.');
  nameIn.addEventListener('input', function() { nameHint.querySelector('code').textContent = '{{secret:' + (nameIn.value || 'name') + '}}'; });
  var kindSel = h('select', { class: 'au-in', id: 'au-cr-kind' }, CRED_KINDS.map(function(k) { return h('option', { value: k[0], selected: (c ? c.kind : 'token') === k[0] }, k[1]); }));
  var val = h('input', { class: 'au-in', id: 'au-cr-val', type: 'password', autocomplete: 'new-password', spellcheck: 'false' });
  var eye = h('button', { type: 'button', class: 'au-eye', 'aria-label': 'Show the value', 'aria-pressed': 'false', on: { click: function() {
    var shown = val.type === 'text';
    val.type = shown ? 'password' : 'text';
    eye.setAttribute('aria-pressed', shown ? 'false' : 'true');
    eye.setAttribute('aria-label', shown ? 'Show the value' : 'Hide the value');
  } } }, ic('eye'));
  var note = h('input', { class: 'au-in', id: 'au-cr-note', value: c ? (c.note || '') : '' });
  var nameErr = h('div', { class: 'au-err', hidden: true }), valErr = h('div', { class: 'au-err', hidden: true });
  var form = h('section', { class: 'au-dlg-sec' },
      h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-cr-name' }, 'Name', key('name', 'Name')), nameIn, nameErr, nameHint),
      h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-cr-kind' }, 'Kind', key('kind', 'Kind')), kindSel),
      h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-cr-val' }, replacing ? 'New value' : 'Value', key('value', 'Value')), h('div', { class: 'au-pw' }, val, eye), valErr,
        h('p', { class: 'nb-help au-rule' }, 'Shown only while you type. Once saved, nobody can read it back; Replace value sets a new one.')),
      h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-cr-note' }, 'Note (optional)', key('note', 'Note')), note));
  var save = function(dd, b) {
        var name = nameIn.value.trim();
        nameErr.hidden = valErr.hidden = true; nameIn.classList.remove('au-bad'); val.classList.remove('au-bad'); dd.setError('');
        if (!NAME_RE.test(name)) { nameErr.textContent = 'Use 1 to 48 lowercase letters, digits and _ (for example github_token).'; nameErr.hidden = false; nameIn.classList.add('au-bad'); nameIn.focus(); return; }
        if (!replacing && ((STATE.vault && STATE.vault.entries) || []).some(function(x) { return x.name === name; })) {
          nameErr.textContent = 'There is already a credential named ' + name + '. Use Replace value on it instead.'; nameErr.hidden = false; nameIn.classList.add('au-bad'); nameIn.focus(); return;
        }
        if (!val.value) { valErr.textContent = 'Give the value.'; valErr.hidden = false; val.classList.add('au-bad'); val.focus(); return; }
        b.disabled = true;
        call('vault', 'set', { name: name, kind: kindSel.value, value: val.value, note: note.value || null }, function(r) {
          b.disabled = false;
          var e = fail(r);
          if (e) { dd.setError(e); return; }
          val.value = '';
          dd.close();
          toast(replacing ? 'The value of ' + name + ' replaced.' : name + ' added.');
          reloadVault(function() { if (STATE.route.tab === 'credentials') renderCredentials(); if (after) after(name); });
        });
  };
  if (inline) {
    // inside another form's drawer (only one drawer or popover is open at a
    // time): the same fields, in place, under what asked for them
    var ierr = h('p', { class: 'nb-help nb-err', role: 'alert', hidden: true });
    var box = h('div', { class: 'au-inlineform', role: 'group', 'aria-label': 'New credential' }, h('div', { class: 'nb-mlabel' }, 'New credential'), form, ierr);
    var di = { setError: function(t) { ierr.textContent = t || ''; ierr.hidden = !t; }, close: function() { box.remove(); if (inline.back) inline.back.focus(); } };
    var sb = btn('Save credential', 'au-primary', function() { save(di, sb); });
    add(box, h('div', { class: 'au-dlg-btns' }, btn('Cancel', 'au-outline', function() { di.close(); }), sb));
    inline.after.insertAdjacentElement('afterend', box);
    nameIn.focus();
    return;
  }
  var d = openDialog({ title: replacing ? 'Replace value' : 'Add credential', sub: replacing ? c.name : 'Encrypted on this machine', kind: 'pop', anchor: anchor || null,
    focus: replacing ? '#au-cr-val' : '#au-cr-name',
    body: form,
    status: replacing ? 'Steps using it get the new value' : 'Not saved yet',
    onClose: function() { val.value = ''; },
    buttons: [{ label: 'Cancel', cls: 'au-outline', cancel: true, run: function() {} },
      { label: 'Save', cls: 'au-primary', run: save }] });
}

// Deleting a credential: the inline type-the-name confirm under its row;
// one in use names what uses it, right there, once.
function deleteCred(c, row, back) {
  var used = c.used_by || [];
  var what = used.length ? 'Used by ' + used.map(function(u) { return (u.name || u.automation || u.server) + ' (' + (u.automation ? 'step ' + u.step : u.field) + ')'; }).join(', ') +
    '. Those stop working until they use another credential. This can’t be undone.' : c.name + ' is deleted from the vault. This can’t be undone.';
  inlineDelete(row, { name: c.name, label: 'Delete credential', back: back, text: what, onDelete: function(done) {
    call('vault', 'delete', { name: c.name, force: used.length > 0 }, function(r) {
      var e = fail(r);
      if (e) { done(e); return; }
      done();
      toast(c.name + ' deleted.');
      reloadVault(function() { if (STATE.route.tab === 'credentials') renderCredentials(); });
    });
  } });
}

// ---------------------------------------------------------------- Connections tab (U5)

var CONN = { open: {}, all: {}, note: {} };
function reloadServers(cb) {
  call('mcp', 'servers', {}, function(r) {
    var e = fail(r);
    if (!e) STATE.servers = r.servers || [];
    if (cb) cb(e);
  });
}
function showConnections() {
  var view = tabView('connections');
  if (!STATE.servers) add(clear(view), h('p', { class: 'au-desc' }, 'Loading…'));
  reloadServers(function(e) {
    if (STATE.route.tab !== 'connections') return;
    if (e) { clear(view); add(view, h('p', { class: 'au-err', role: 'alert' }, e)); return; }
    renderConnections();
  });
}
// After an OAuth sign-in in another tab, coming back refreshes the list.
window.addEventListener('focus', function() { if (STATE.route.tab === 'connections' && CONN.signing) { CONN.signing = false; CONN.note = {}; showConnections(); } });

function renderConnections() {
  var view = clear(tabView('connections'));
  var list = STATE.servers || [];
  add(view, sectionHead('Connections', list.length, 'MCP servers: programs or services whose tools a step can call. Their sign-in details live in Credentials.'));
  if (!list.length) {
    var es = h('div', { class: 'au-listbody' });
    add(view, es);
    UI.state(es, { kind: 'empty', text: 'No MCP servers yet.', help: 'Add one to use its tools in a step.', action: { label: 'Add server', onClick: function() { serverDialog(null); } } });
    return;
  }
  var table = h('div', { class: 'au-table au-xlist', role: 'table', 'aria-label': 'MCP servers' },
    h('div', { class: 'au-thead', role: 'row' }, h('span', null, 'Server'), h('span', { class: 'au-c-tr' }, 'Runs as'), h('span', { class: 'au-c-where' }, 'Address'),
      h('span', { class: 'au-c-tools' }, 'Tools'), h('span')));
  list.forEach(function(sv) { add(table, serverRow(sv)); });
  add(view, table);
}
function serverAddress(sv) { return sv.transport === 'stdio' ? [sv.command].concat(sv.args || []).join(' ') : sv.url; }
function serverRow(sv) {
  var row;
  var st = sv.status || {};
  var open = !!CONN.open[sv.id];
  var dot = st.connected ? 'on' : st.state === 'error' ? 'err' : 'off';
  var line;
  var note = CONN.note[sv.id];
  if (note) { line = h('div', { class: 'au-statusline' + (note.bad ? ' au-bad' : ''), role: note.bad ? 'alert' : 'status' }, h('span', null, note.text)); if (note.bad) dot = 'err'; }
  else if (st.needs_sign_in) line = h('div', { class: 'au-statusline' }, h('span', null, 'Needs sign-in (OAuth)'), h('button', { type: 'button', class: 'au-link', on: { click: function(e) { e.stopPropagation(); signIn(sv); } } }, 'Sign in'));
  else if (st.connected) line = h('div', { class: 'au-statusline' }, 'Connected' + (st.server_name ? ' · ' + st.server_name + (st.server_version ? ' ' + st.server_version : '') : ''));
  else if (st.state === 'error' || st.last_error) line = [h('div', { class: 'au-statusline au-bad' }, h('span', null, st.last_error || 'Could not connect.'),
    h('button', { type: 'button', class: 'au-link', on: { click: function(e) { e.stopPropagation(); reconnect(sv); } } }, 'Reconnect')), errDetail(st.last_error_detail)];
  else line = h('div', { class: 'au-statusline' }, h('span', null, 'Not connected'), h('button', { type: 'button', class: 'au-link', on: { click: function(e) { e.stopPropagation(); reconnect(sv); } } }, 'Connect'));
  // the status dot sits beside its words (DESIGN.md §X.14)
  var first = Array.isArray(line) ? line[0] : line;
  first.insertBefore(h('span', { class: 'nb-dot ' + (dot === 'on' ? 'ok' : dot === 'err' ? 'bad' : 'off'), 'aria-hidden': 'true' }), first.firstChild);
  var T = TOOLS[sv.id];
  var count = T && T.tools ? T.tools.length : st.tool_count;
  var more = iconBtn('more', 'More: ' + sv.name, function(e) {
    e.stopPropagation();
    var items = [{ label: st.connected ? 'Reconnect' : 'Connect', run: function() { reconnect(sv); } }];
    if (sv.auth && sv.auth.kind === 'oauth') items.push({ label: 'Sign in', run: function() { signIn(sv); } });
    items.push({ label: 'Edit', run: function() { serverDialog(sv); } }, { label: 'Remove server…', danger: true, run: function() { removeServer(sv, row, more); } });
    openMenu(more, items);
  }, 'au-more');
  more.setAttribute('aria-haspopup', 'menu');
  row = h('div', { class: 'au-row' + (open ? ' au-open' : ''), role: 'row', tabindex: '0', 'aria-expanded': open ? 'true' : 'false', 'aria-label': sv.name + ', ' + (st.connected ? 'connected' : 'not connected') + '. Show its tools' },
    h('div', { class: 'au-cell au-c-name' }, nameKey('au-name', sv.name, sv.id, null, 'Server ID'), line),
    h('div', { class: 'au-cell au-c-tr' }, h('span', { class: 'au-chip' }, sv.transport === 'stdio' ? 'Local program' : 'Remote')),
    h('div', { class: 'au-cell au-c-where au-ell', title: serverAddress(sv) }, serverAddress(sv)),
    h('div', { class: 'au-cell au-c-tools' + (count == null ? ' au-none' : '') }, count == null ? '—' : String(count)),
    more);
  if (open) add(row, toolsBlock(sv));
  rowKeys(row, function(e) {
    if (e && e.target && e.target.closest('.au-tools')) return;
    CONN.open[sv.id] = !open;
    if (!open) loadToolsFor(sv);
    renderConnections();
    var again = ROOT.querySelector('.au-xlist .au-row[aria-label^="' + CSS.escape(sv.name) + ',"]'); if (again) again.focus();
  });
  return row;
}
function loadToolsFor(sv) {
  if (TOOLS[sv.id] && TOOLS[sv.id].tools) return;
  TOOLS[sv.id] = { loading: true };
  call('mcp', 'tools', { server: sv.id, refresh: false }, function(r) {
    var e = fail(r);
    TOOLS[sv.id] = e ? { error: e, detail: r && r.detail } : { tools: r.tools || [] };
    if (STATE.route.tab === 'connections') renderConnections();
  });
}
// The server's tools: names and descriptions as text only (they come from
// the server, so they are untrusted).
function toolsBlock(sv) {
  var T = TOOLS[sv.id] || { loading: true };
  var box = h('div', { class: 'au-tools' });
  if (T.loading) { add(box, h('div', { class: 'au-tool au-tool-msg' }, 'Asking ' + sv.name + ' for its tools…')); return box; }
  if (T.error) { add(box, h('div', { class: 'au-tool au-tool-msg au-errtext' }, T.error, errDetail(T.detail))); return box; }
  if (!T.tools.length) { add(box, h('div', { class: 'au-tool au-tool-msg' }, 'This server offers no tools.')); return box; }
  var all = !!CONN.all[sv.id], shown = all ? T.tools : T.tools.slice(0, 6);
  shown.forEach(function(t) {
    var req = ((t.input_schema && t.input_schema.required) || []);
    add(box, h('div', { class: 'au-tool' }, h('code', null, t.name),
      h('div', { class: 'au-tool-d' }, t.description || h('span', { class: 'au-none' }, 'No description.'),
        req.length ? h('span', { class: 'au-tool-req' }, 'needs ', req.map(function(n, k) { return [k ? ', ' : '', h('b', null, n)]; })) : null)));
  });
  if (T.tools.length > 6) add(box, h('div', { class: 'au-tool au-tool-more' }, h('button', { type: 'button', class: 'au-link', on: { click: function(e) {
    e.stopPropagation(); CONN.all[sv.id] = !all; renderConnections();
  } } }, all ? 'Show fewer' : 'Show all ' + T.tools.length + ' tools')));
  return box;
}
// Connect and Sign in say how they're going on the server's own row (its
// status line), and why when they fail: CONN.note[id] = {text, bad}.
function serverNote(sv, text, bad) {
  if (text) CONN.note[sv.id] = { text: text, bad: !!bad }; else delete CONN.note[sv.id];
  if (STATE.route.tab === 'connections') renderConnections();
}
function reconnect(sv) {
  serverNote(sv, 'Connecting…');
  call('mcp', 'connect', { id: sv.id }, function(r) {
    var e = fail(r);
    delete TOOLS[sv.id];
    if (e) CONN.note[sv.id] = { text: 'Couldn’t connect: ' + e, bad: true };
    else { delete CONN.note[sv.id]; toast('Connected to ' + sv.name + '.'); }
    reloadServers(function() { if (STATE.route.tab === 'connections') renderConnections(); });
  });
}
function signIn(sv) {
  serverNote(sv, null);
  call('mcp', 'oauth_start', { server: sv.id, origin: location.origin }, function(r) {
    var e = fail(r);
    if (e) { serverNote(sv, 'Couldn’t start signing in: ' + e, true); return; }
    var url = r.url || (r.data && r.data.url);
    if (!url || !/^https?:\/\//i.test(url)) { serverNote(sv, 'The server gave no sign-in page.', true); return; }
    CONN.signing = true;
    window.open(url, '_blank', 'noopener');
    serverNote(sv, 'Finish signing in on the page that opened, then come back here.');
  });
}
function removeServer(sv, row, back) {
  inlineDelete(row, { name: sv.name, label: 'Remove server', back: back, text: sv.name + ' is removed. Steps that use its tools fail until you pick another server.', onDelete: function(done) {
    call('mcp', 'remove_server', { id: sv.id }, function(r) {
      var e = fail(r);
      if (e) { done(e); return; }
      done();
      var used = r.used_by || (r.data && r.data.used_by) || [];
      toast(sv.name + ' removed.' + (used.length ? ' ' + used.length + (used.length === 1 ? ' step uses' : ' steps use') + ' it.' : ''));
      delete TOOLS[sv.id];
      reloadServers(function() { if (STATE.route.tab === 'connections') renderConnections(); });
    });
  } });
}

// Add or edit a server: name, how it runs (remote URL or local program),
// and its sign-in; secrets are credential names from the vault.
function credSelect(id, value, onchange) {
  var names = ((STATE.vault && STATE.vault.entries) || []).map(function(e) { return e.name; });
  var sel = h('select', { class: 'au-in au-mono', id: id, on: { change: function() {
    if (this.value === '__new') {
      var s = this;
      s.value = value || '';
      if (!sel.parentNode.parentNode.querySelector('.au-inlineform')) credDialog(null, function(name) { refill(name); onchange(name); }, null, { after: sel, back: sel });
      return;
    }
    value = this.value; onchange(this.value);
  } } });
  function refill(v) {
    value = v;
    clear(sel);
    var list = ((STATE.vault && STATE.vault.entries) || []).map(function(e) { return e.name; });
    add(sel, h('option', { value: '', selected: !v }, list.length ? 'Choose a credential' : 'No credentials yet'),
      list.map(function(n) { return h('option', { value: n, selected: n === v }, n); }),
      v && list.indexOf(v) === -1 ? h('option', { value: v, selected: true }, v + ' (missing)') : null,
      h('option', { value: '__new' }, 'New credential…'));
  }
  refill(value);
  return sel;
}
function serverDialog(sv) {
  var editing = !!sv;
  var m = sv ? deep(sv) : { name: '', transport: 'http', url: '', command: '', args: [], cwd: '', env: {}, auth: { kind: 'none' } };
  if (!m.auth) m.auth = { kind: 'none' };
  if (!m.env) m.env = {};
  var body = h('div');
  var d;
  function draw() {
    clear(body);
    var nameIn = h('input', { class: 'au-in', id: 'au-sv-name', value: m.name, on: { input: function() { m.name = this.value; } } });
    var choice = function(val, title, desc) {
      return h('label', { class: 'au-choice' }, h('input', { type: 'radio', name: 'au-sv-tr', value: val, checked: m.transport === val, on: { change: function() { m.transport = val; if (val === 'stdio' && m.auth.kind !== 'none') m.auth = { kind: 'none' }; draw(); var r = body.querySelector('input[value="' + val + '"]'); if (r) r.focus(); } } }),
        h('span', { class: 'au-choice-box' }, h('span', { class: 'au-radio' }), h('span', null, h('span', { class: 'au-choice-t' }, title), h('span', { class: 'au-choice-d au-hint' }, desc))));
    };
    add(body, h('section', { class: 'au-dlg-sec' },
      h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-name' }, 'Name', key('name', 'Name')), nameIn),
      h('div', { class: 'au-field' }, h('div', { class: 'au-lbl', id: 'au-sv-tr-l' }, 'Runs as', key('transport', 'Runs as')),
        h('div', { class: 'au-choices', role: 'radiogroup', 'aria-labelledby': 'au-sv-tr-l' },
          choice('http', 'Remote server', 'A service at a URL (streamable HTTP).'),
          choice('stdio', 'Local program', 'A program on this machine that talks over stdin and stdout.')))));
    var sec = h('section', { class: 'au-dlg-sec' });
    if (m.transport === 'http') {
      add(sec, h('div', { class: 'au-dlg-sec-t' }, 'Server'),
        h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-url' }, 'URL', key('url', 'URL')),
          h('input', { class: 'au-in au-mono', id: 'au-sv-url', value: m.url || '', placeholder: 'https://example.com/mcp', on: { input: function() { m.url = this.value; } } })),
        h('div', { class: 'au-field' }, h('div', { class: 'au-lbl' }, 'Sign-in', key('auth.kind', 'Sign-in')),
          seg([['none', 'None'], ['bearer', 'Bearer token'], ['header', 'Header'], ['oauth', 'OAuth']], m.auth.kind || 'none', 'Sign-in', function(k) {
            m.auth = { kind: k, secret: k === 'bearer' || k === 'header' ? (m.auth.secret || '') : undefined, header: k === 'header' ? (m.auth.header || '') : undefined };
            draw();
          }, 'au-seg-full')));
      if (m.auth.kind === 'bearer' || m.auth.kind === 'header') {
        if (m.auth.kind === 'header') add(sec, h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-hn' }, 'Header name', key('auth.header', 'Header name')),
          h('input', { class: 'au-in au-mono', id: 'au-sv-hn', value: m.auth.header || '', placeholder: 'X-Api-Key', on: { input: function() { m.auth.header = this.value; } } })));
        add(sec, h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-cred' }, 'Credential', key('auth.secret', 'Credential')),
          credSelect('au-sv-cred', m.auth.secret, function(v) { m.auth.secret = v; }),
          h('div', { class: 'au-hint' }, m.auth.kind === 'bearer' ? 'Sent as Authorization: Bearer …. The value stays in the vault.' : 'Sent in that header. The value stays in the vault.')));
      }
      if (m.auth.kind === 'oauth') add(sec,
        h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-cid' }, 'Client id', h('span', { class: 'au-lbl-opt' }, 'optional'), key('auth.client_id', 'Client id')),
          h('input', { class: 'au-in au-mono', id: 'au-sv-cid', value: m.auth.client_id || '', placeholder: 'Registered automatically when empty', on: { input: function() { m.auth.client_id = this.value; } } })),
        h('div', { class: 'au-hint' }, 'After saving, use Sign in: the provider’s page opens, and the tokens go into Credentials.'));
    } else {
      add(sec, h('div', { class: 'au-dlg-sec-t' }, 'Program'),
        h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-cmd' }, 'Command', key('command', 'Command')),
          h('input', { class: 'au-in au-mono', id: 'au-sv-cmd', value: m.command || '', placeholder: 'npx', on: { input: function() { m.command = this.value; } } })),
        h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-args' }, 'Arguments', h('span', { class: 'au-lbl-opt' }, 'one per line'), key('args', 'Arguments')),
          codeArea((m.args || []).join('\n'), 'au-sv-args', function(t) { m.args = t.split('\n').map(function(x) { return x.trim(); }).filter(Boolean); }, { rows: 2 })),
        h('div', { class: 'au-field' }, h('label', { class: 'au-lbl', for: 'au-sv-cwd' }, 'Working folder', h('span', { class: 'au-lbl-opt' }, 'optional'), key('cwd', 'Working folder')),
          h('input', { class: 'au-in au-mono', id: 'au-sv-cwd', value: m.cwd || '', placeholder: 'runtime/automations/work', 'aria-describedby': 'au-sv-cwd-r', on: { input: function() { m.cwd = this.value; } } }),
          h('p', { class: 'nb-help au-rule', id: 'au-sv-cwd-r' }, 'Empty: runtime/automations/work.')),
        h('div', { class: 'au-field' }, h('div', { class: 'au-lbl' }, 'Environment', key('env', 'Environment')),
          kvRows(m.env, { keyLabel: 'Variable name', valueLabel: 'credential', addLabel: 'Add variable', newKey: 'NAME', prefix: 'svenv', templates: false,
            secretPick: function(obj, k) { var c = credSelect('au-sv-env-' + k, obj[k], function(v) { obj[k] = v; }); c.setAttribute('aria-label', k + ' credential'); return c; } }),
          h('div', { class: 'au-hint' }, 'Each variable gets the value of a credential, filled in when the program starts.')),
        h('div', { class: 'au-warn' }, 'This runs a program on this machine with Newbound’s permissions: it can read and change anything Newbound can. Add only programs you trust.'));
    }
    add(body, sec);
  }
  draw();
  d = openDialog({ title: editing ? 'Edit server' : 'Add server', sub: editing ? sv.name : 'Tools that steps can call', body: body,
    status: 'Connects when you save',
    buttons: [{ label: 'Cancel', cls: 'au-outline', cancel: true, run: function() {} },
      { label: editing ? 'Save' : 'Add server', cls: 'au-primary', run: function(dd, b) {
        dd.setError('');
        if (!m.name.trim()) { dd.setError('Give the server a name.'); body.querySelector('#au-sv-name').focus(); return; }
        var out = { name: m.name.trim(), transport: m.transport, auth: { kind: m.auth.kind || 'none' } };
        if (editing) out.id = sv.id;
        if (m.transport === 'http') {
          out.url = (m.url || '').trim();
          if (!/^https?:\/\//i.test(out.url)) { dd.setError('The URL must start with http:// or https://.'); return; }
          if (out.auth.kind === 'bearer' || out.auth.kind === 'header') {
            if (!m.auth.secret) { dd.setError('Choose the credential to send.'); return; }
            out.auth.secret = m.auth.secret;
            if (out.auth.kind === 'header') { if (!(m.auth.header || '').trim()) { dd.setError('Give the header name.'); return; } out.auth.header = m.auth.header.trim(); }
          }
          if (out.auth.kind === 'oauth' && (m.auth.client_id || '').trim()) out.auth.client_id = m.auth.client_id.trim();
        } else {
          out.command = (m.command || '').trim();
          if (!out.command) { dd.setError('Give the program to run.'); return; }
          out.args = m.args || []; out.cwd = (m.cwd || '').trim(); out.env = {};
          for (var k in m.env) { if (!m.env[k]) { dd.setError('Choose a credential for ' + k + ', or remove it.'); return; } out.env[k] = m.env[k]; }
        }
        b.disabled = true;
        dd.setStatus('Saving and connecting…');
        call('mcp', 'add_server', { server: out }, function(r) {
          b.disabled = false;
          var e = fail(r);
          if (e) { dd.setStatus('Connects when you save'); dd.setError(e); return; }
          var id = r.id || (r.server && r.server.id);
          dd.close();
          toast((editing ? 'Saved ' : 'Added ') + out.name + '.');
          if (id) { delete TOOLS[id]; call('mcp', 'connect', { id: id }, function() { reloadServers(function() { if (STATE.route.tab === 'connections') renderConnections(); }); }); }
          reloadServers(function() { if (STATE.route.tab === 'connections') renderConnections(); });
        });
      } }] });
}

// ---------------------------------------------------------------- the beginner flow (7-BEGINNER)
// New automations start from a sentence ("When ___, then ___") or a recipe
// with blanks; each step can be tried on its own; values read as plain words.
// Everything here works with no AI: the Agent app adds nothing to it.

// Plain names for output fields (automations.describe uses the same words).
var FIELD_LABELS = {
  ok: 'Worked', ms: 'Took', error: 'Error', stdout: 'Output text', stderr: 'Errors text', exit_code: 'Exit code',
  timed_out: 'Ran out of time', http_status: 'Answer', json: 'Answer data', body_text: 'Answer text', headers: 'Answer headers',
  up: 'Is up', down: 'Is down', online: 'Is online', offline: 'Is offline', any_over: 'A disk is over the limit',
  none_over: 'No disk is over the limit', over: 'Disks over the limit', disks: 'Disks', warn_percent: 'Warning level',
  value: 'Value', path: 'Path', bytes: 'Size in bytes', files: 'Files', folders: 'Folders', skipped: 'Skipped',
  name: 'Name', parent: 'Folder above', more: 'More than shown', structured: 'Tool answer', text: 'Text', content: 'Content',
  at: 'When it started', data: 'Data', body: 'Body', query: 'Address parameters', method: 'Method'
};
function fieldLabel(path) {
  path = String(path);
  if (/^secret:/.test(path)) return 'Credential ' + path.slice(7);
  if (path === 'run.id') return 'This run’s id';
  if (path === 'automation.name') return 'This automation’s name';
  if (/^steps\.[^.]+\.error$/.test(path)) return 'Step error';
  if (/\.output\.error$/.test(path)) return 'Problem';
  if (/\.output\.ms$/.test(path)) return 'Answer time';
  var parts = path.split('.'), last = parts[parts.length - 1];
  return FIELD_LABELS[last] || last.replace(/_/g, ' ');
}
// "Open my website › Answer" for steps.s1.output.http_status
function plainPath(path) {
  var m = /^steps\.([^.]+)\./.exec(path);
  if (m && EDIT) {
    var s = EDIT.rec.steps.filter(function(x) { return x.id === m[1]; })[0];
    return (s ? (s.name || KIND[s.kind].label) : 'Step ' + m[1]) + ' › ' + fieldLabel(path);
  }
  if (/^trigger\./.test(path)) return 'Trigger › ' + fieldLabel(path);
  return fieldLabel(path);
}
// The path when a value is exactly one template, else null.
function wholeTemplate(v) {
  var m = /^\s*\{\{\s*([^{}]+?)\s*\}\}\s*$/.exec(typeof v === 'string' ? v : '');
  return m ? m[1] : null;
}
function showValue(v) {
  if (v === undefined) return '';
  if (v === null) return 'nothing';
  if (typeof v === 'string') return v;
  return JSON.stringify(v);
}

// ---- moments (triggers) and goals (steps), in plain words

var MOMENTS = [
  { kind: 'schedule', icon: 'clock', label: 'At a time I choose', desc: 'Every night at 2:00, every Monday, every 15 minutes…',
    make: function() { return { kind: 'schedule', every: { n: 1, unit: 'days' }, at: '09:00' }; } },
  { kind: 'manual', icon: 'hand', label: 'When I press a button', desc: 'It waits until you run it yourself.',
    make: function() { return { kind: 'manual' }; } },
  { kind: 'event', icon: 'bolt', label: 'When something happens in Newbound', desc: 'Another app says so, for example a camera saw motion.',
    make: function() { return { kind: 'event', app: '', event: '', match: {} }; } },
  { kind: 'webhook', icon: 'link', label: 'When another program calls a web address', desc: 'For services that can “ping” a link, like a form or a shop.',
    make: function() { return { kind: 'webhook' }; } }
];

function hasCommand(lib, ctl, cmd) {
  return ((STATE.catalog && STATE.catalog.commands) || []).some(function(c) { return c.lib === lib && c.ctl === ctl && c.cmd === cmd; });
}
function connectorLibs() {
  var seen = {};
  ((STATE.catalog && STATE.catalog.commands) || []).forEach(function(c) { if (/^conn_/.test(c.lib)) seen[c.lib] = 1; });
  return Object.keys(seen).sort();
}
function actionStep(cmd, params, name) {
  var s = newStep('command');
  s.name = name;
  s.params = { lib: 'automations', ctl: 'actions', cmd: cmd, params: params };
  return s;
}
// A chat message: Slack and Teams read "text", Discord reads "content".
function chatStep(text, url, name) {
  var s = newStep('http');
  s.name = name || 'Post to a chat';
  s.params = { method: 'POST', url: url || '', headers: {}, query: {}, json: { text: text || '', content: text || '' } };
  return s;
}
function needsAction(cmd) { return hasCommand('automations', 'actions', cmd) ? null : 'This instance’s Automations is too old for this. Update it.'; }
var GOALS = [
  { group: 'Tell someone', id: 'chat', icon: 'chat', label: 'Post to a chat', desc: 'Slack, Discord, Teams or any chat with a webhook address.',
    make: function() { return chatStep(''); } },
  { group: 'Files', id: 'zip', icon: 'zip', label: 'Zip a folder', desc: 'On this machine or another one.',
    avail: function() { return needsAction('zip'); }, make: function() { return actionStep('zip', { srcdir: '', destfile: '' }, 'Zip a folder'); } },
  { group: 'Files', id: 'browse', icon: 'folder', label: 'List a folder', desc: 'Use the names of its files in the next steps.',
    avail: function() { return needsAction('browse'); }, make: function() { return actionStep('browse', { path: '' }, 'List a folder'); } },
  { group: 'My machines', id: 'disks', icon: 'disk', label: 'Check disk space', desc: 'How full each disk is, in percent.',
    avail: function() { return needsAction('disks'); }, make: function() { return actionStep('disks', { warn_percent: 90 }, 'Check disk space'); } },
  { group: 'My machines', id: 'online', icon: 'peer', label: 'Is a machine online?', desc: 'Yes or no, right now.',
    avail: function() { return needsAction('peer_online'); }, make: function() { return actionStep('peer_online', { peer: '' }, 'Is a machine online?'); } },
  { group: 'My machines', id: 'script', icon: 'term', label: 'Run a script', desc: 'A shell or Python script, here or on another machine.',
    make: function() { var s = newStep('script'); s.name = 'Run a script'; return s; } },
  { group: 'The web', id: 'site', icon: 'globe', label: 'Check a website', desc: 'Did it answer, how fast, with which code.',
    avail: function() { return needsAction('check_site'); }, make: function() { return actionStep('check_site', { url: '', timeout_secs: 10 }, 'Check a website'); } },
  { group: 'The web', id: 'http', icon: 'link', label: 'Call a web address', desc: 'GET or POST, with JSON or a form.',
    make: function() { var s = newStep('http'); s.name = 'Call a web address'; return s; } },
  { group: 'The web', id: 'app', icon: 'plug', label: 'Use a connected app', desc: 'An app you added on the Connections tab.',
    avail: function() { return connectorLibs().length || (STATE.servers || []).length ? null : 'connections-none'; },
    make: function() {
      if (!connectorLibs().length) { var m = newStep('mcp'); m.name = 'Use a connected app'; return m; }
      var c = newStep('command'); c.name = 'Use a connected app'; c.params.lib = connectorLibs()[0]; return c;
    } },
  { group: 'Decide', id: 'cond', icon: 'branch', label: 'Only continue if…', desc: 'Stop here unless something is true, like “the site is down”.',
    make: function() { var s = newStep('condition'); s.name = 'Only continue if…'; return s; } }
];
var OWN_KINDS = ['command', 'script', 'http', 'mcp'];

// The goal menu (Add step everywhere, and "what to do" on the start screen).
// onPick(step) gets a new step; the raw kinds sit in "Build your own".
function goalMenuBody(onPick) {
  var body = h('div', { class: 'au-goals' });
  var grid = h('div', { class: 'au-goalgrid' });
  var groups = [];
  GOALS.forEach(function(g) { if (groups.indexOf(g.group) === -1) groups.push(g.group); });
  groups.forEach(function(name) {
    var sec = h('div', { class: 'au-goalsec' + (name === 'Decide' ? ' au-goalsec-wide' : '') }, h('div', { class: 'au-goallbl' }, name));
    GOALS.filter(function(g) { return g.group === name; }).forEach(function(g) {
      var why = g.avail ? g.avail() : null;
      var d;
      if (why === 'connections-none') d = h('span', { class: 'au-kd' }, 'No connected apps yet. Add one on the ', h('a', { href: '#connections', on: { click: function(e) { e.stopPropagation(); closePop(); } } }, 'Connections'), ' tab.');
      else if (why) d = h('span', { class: 'au-kd' }, why);
      else d = h('span', { class: 'au-kd' }, g.desc);
      add(sec, h('button', { type: 'button', role: 'menuitem', class: 'au-kindrow au-goal', 'aria-disabled': why ? 'true' : null, dataset: { goal: g.id },
        on: { click: function(e) { if (why) { e.preventDefault(); return; } onPick(g.make(), g); } } },
        ic(g.icon), h('span', null, h('span', { class: 'au-kt' }, g.label), d)));
    });
    add(grid, sec);
  });
  add(body, grid);
  var own = h('div', { class: 'au-own' }, h('span', { class: 'au-own-lbl' }, 'Build your own:'));
  OWN_KINDS.forEach(function(kind) {
    var why = kindAvailable(kind);
    add(own, h('button', { type: 'button', role: 'menuitem', class: 'au-btn au-btn-sm au-outline au-ownbtn', 'aria-disabled': why ? 'true' : null,
      title: why === 'mcp-none' ? 'No MCP servers yet. Add one in Connections.' : why || KIND[kind].desc,
      on: { click: function(e) { if (why) { e.preventDefault(); return; } onPick(newStep(kind), null); } } }, ic(KIND[kind].icon), KIND[kind].label));
  });
  add(body, own);
  body.addEventListener('keydown', function(e) {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp' && e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    var items = [].slice.call(body.querySelectorAll('[role="menuitem"]:not([aria-disabled])'));
    var i = items.indexOf(document.activeElement);
    if (i === -1) return;
    e.preventDefault();
    var fwd = e.key === 'ArrowDown' || e.key === 'ArrowRight';
    items[(i + (fwd ? 1 : -1) + items.length) % items.length].focus();
  });
  return body;
}

// ↑ ↓ (and ← →) move between the menu items of a list.
function arrowNav(el) {
  el.addEventListener('keydown', function(e) {
    if (['ArrowDown', 'ArrowUp', 'ArrowRight', 'ArrowLeft'].indexOf(e.key) === -1) return;
    var items = [].slice.call(el.querySelectorAll('[role="menuitem"]:not([aria-disabled]), [role="option"]'));
    var i = items.indexOf(document.activeElement);
    if (i === -1 || !items.length) return;
    e.preventDefault();
    var fwd = e.key === 'ArrowDown' || e.key === 'ArrowRight';
    items[(i + (fwd ? 1 : -1) + items.length) % items.length].focus();
  });
  return el;
}

// ---- the start screen (#new, and the empty state)

var START = { moment: null, goal: null, open: null };
function renderStart(view, empty) {
  clear(view);
  var page = h('div', { class: 'au-start' });
  // the page heading (§X.5); "Automations" in the header leads back
  add(page, h('div', { class: 'nb-ph au-start-top' },
    h('h2', null, 'What should happen?'),
    h('p', null, (empty ? 'No automations yet. ' : '') + 'Pick a moment and something to do. You can add more steps after.')));
  catalogNote(page, function() { renderStart(view, empty); });
  var mom = START.moment ? MOMENTS.filter(function(m) { return m.kind === START.moment; })[0] : null;
  var goal = START.goal ? GOALS.filter(function(g) { return g.id === START.goal; })[0] : null;
  function blank(which, filled, icon, empty, label) {
    var open = START.open === which;
    return h('button', { type: 'button', class: 'au-bl' + (filled ? '' : ' au-bl-empty') + (open ? ' au-bl-open' : ''), 'aria-expanded': open ? 'true' : 'false',
      'aria-label': label + ': ' + (filled || empty), on: { click: function() { START.open = open ? null : which; renderStart(view, empty_); } } },
      ic(icon), filled || empty, ic('chev', 'au-bl-chev'));
  }
  var empty_ = empty;
  var sentence = h('div', { class: 'au-sentence' },
    h('span', { class: 'au-word' }, 'When'), ' ',
    blank('moment', mom && mom.label.replace(/^When /, '').replace(/^At /, 'at '), mom ? mom.icon : 'clock', 'choose a moment', 'When'),
    h('span', { class: 'au-word' }, ', then'), ' ',
    blank('goal', goal && goal.label.charAt(0).toLowerCase() + goal.label.slice(1), goal ? goal.icon : 'hand', 'choose what to do', 'Then'));
  var card = h('div', { class: 'au-card au-start-card' }, sentence);
  if (START.open === 'moment') {
    var list = h('div', { class: 'au-optlist', role: 'menu', 'aria-label': 'Moments' }, h('div', { class: 'au-goallbl' }, 'A moment'));
    MOMENTS.forEach(function(m) {
      add(list, h('button', { type: 'button', role: 'menuitem', class: 'au-kindrow' + (START.moment === m.kind ? ' au-hl' : ''),
        on: { click: function() { START.moment = m.kind; START.open = START.goal ? null : 'goal'; afterPick(); } } },
        ic(m.icon), h('span', null, h('span', { class: 'au-kt' }, m.label), h('span', { class: 'au-kd' }, m.desc))));
    });
    add(card, arrowNav(list));
  } else if (START.open === 'goal') {
    add(card, h('div', { class: 'au-optlist' }, goalMenuBody(function(step, g) {
      START.goal = g ? g.id : null;
      START.pending = step;
      START.open = START.moment ? null : 'moment';
      afterPick();
    })));
  }
  add(page, card);
  function afterPick() {
    if (START.moment && (START.goal || START.pending)) {
      var m = MOMENTS.filter(function(x) { return x.kind === START.moment; })[0];
      var step = START.pending || GOALS.filter(function(g) { return g.id === START.goal; })[0].make();
      step.id = 's1';
      var rec = blankAutomation();
      rec.name = step.name || 'New automation';
      rec.trigger = m.make();
      rec.steps = [step];
      START = { moment: null, goal: null, open: null };
      STATE.draft = { rec: rec, mode: 'simple' };
      go('#new/draft');
      return;
    }
    renderStart(view, empty_);
    var first = view.querySelector('.au-optlist [role="menuitem"]:not([aria-disabled])');
    if (first) first.focus();
  }
  add(page, h('div', { class: 'au-recipes-head' }, h('div', { class: 'au-sec-lbl nb-mlabel' }, 'Or start from a recipe')));
  add(page, h('div', { class: 'au-starters au-recipes' }, RECIPES.map(function(r) {
    var why = r.avail ? r.avail() : null;
    return h('button', { type: 'button', class: 'au-starter au-recipe', 'aria-disabled': why ? 'true' : null, title: why || null,
      on: { click: function() { if (!why) go('#new/r-' + r.id); } } },
      h('span', { class: 'au-starter-ic' }, ic(r.icon)), h('span', { class: 'au-starter-t' }, r.title),
      h('span', { class: 'au-recipe-d' }, why || r.desc), h('span', { class: 'au-starter-m au-hint' }, r.uses));
  })));
  add(page, h('div', { class: 'au-scratch' }, h('span', null, 'Done this before?'),
    btn('Open the full editor', 'au-outline', function() { go('#new/full'); })));
  add(view, page);
}

// ---- recipes: a sentence with blanks; each blank is one field of a normal step

function machineList() { return starterMachines(); }   // [{id|null, name}]
function machineNames(ids) {
  return (ids || []).map(function(id) { return id ? peerName(id) : 'this machine'; }).join(', ');
}
function chatTarget(v) { return v && v.secret ? '{{secret:' + v.secret + '}}' : (v && v.url) || ''; }
function chatName(v) { return v && v.secret ? v.secret : v && v.url ? hostOf(v.url) : ''; }
function hostOf(u) { var m = /^[a-z]+:\/\/([^/?#]+)/i.exec(u || ''); return m ? m[1] : u; }
function everyText(v) {
  if (!v) return '';
  var one = v.unit.replace(/s$/, '');
  return v.n === 1 ? one : v.n + ' ' + v.unit;
}
function timeText(t) { var m = /^0?(\d+):(\d\d)$/.exec(t || ''); return m ? m[1] + ':' + m[2] : t; }
function joinPath(dir, file) { var sep = dir.indexOf('\\') !== -1 && dir.indexOf('/') === -1 ? '\\' : '/'; return dir.replace(/[\\/]+$/, '') + sep + file; }
function lastSeg(p) { var s = String(p || '').replace(/[\\/]+$/, ''); return s.split(/[\\/]/).pop() || s; }
function schedTrigger(every, at) {
  var t = { kind: 'schedule', every: { n: every.n, unit: every.unit } };
  if ((every.unit === 'days' || every.unit === 'weeks') && at) t.at = at;
  return t;
}

var RECIPES = [
  { id: 'backup', icon: 'zip', title: 'Back up a folder every night', desc: 'Zip a folder and keep the copy somewhere safe.', uses: 'Schedule · actions.zip',
    avail: function() { return needsAction('zip'); },
    values: function() { return { every: { n: 1, unit: 'days' }, at: '02:00', folder: null, where: null, fail: null, chat: null }; },
    blanks: function(v) {
      var b = [{ id: 'every', kind: 'every', empty: 'how often' }, { id: 'folder', kind: 'folder', empty: 'choose a folder' },
        { id: 'where', kind: 'folder', empty: 'choose where' }, { id: 'fail', kind: 'choice', empty: 'what if it fails',
          options: [['chat', 'post to a chat if it fails'], ['runs', 'just mark it failed']] }];
      if (v.every && (v.every.unit === 'days' || v.every.unit === 'weeks')) b.splice(1, 0, { id: 'at', kind: 'time', empty: 'what time' });
      if (v.fail === 'chat') b.push({ id: 'chat', kind: 'chat', empty: 'which chat' });
      return b;
    },
    say: function(v) {
      var out = ['Every', ' ', 'every'];
      if (v.every && (v.every.unit === 'days' || v.every.unit === 'weeks')) out.push(' at ', 'at');
      out.push(', zip ', 'folder', ' into ', 'where', ', and ', 'fail');
      if (v.fail === 'chat') out.push(' in ', 'chat');
      out.push('.');
      return out;
    },
    build: function(v) {
      var rec = blankAutomation();
      rec.name = v.folder ? 'Back up ' + lastSeg(v.folder) : 'Back up a folder';
      rec.trigger = schedTrigger(v.every, v.at);
      var s = actionStep('zip', { srcdir: v.folder || '', destfile: v.where ? joinPath(v.where, 'backup-{{run.id}}.zip') : '' }, v.folder ? 'Zip ' + lastSeg(v.folder) : 'Zip the folder');
      s.id = 's1'; s.timeout_secs = 3600;
      rec.steps = [s];
      rec.timeout_secs = 7200;
      var companion = v.fail === 'chat' ? { name: rec.name + ': tell me it failed', trigger: { kind: 'manual' },
        steps: [Object.assign(chatStep(rec.name + ' failed: {{trigger.data.error}}', chatTarget(v.chat), 'Post to ' + (chatName(v.chat) || 'the chat')), { id: 's1' })] } : null;
      return { rec: rec, companion: companion };
    } },
  { id: 'disks', icon: 'disk', title: 'Warn me when a disk is almost full', desc: 'Checks every machine you pick, once an hour.', uses: 'Schedule · actions.disks · HTTP',
    avail: function() { return needsAction('disks'); },
    values: function() { return { every: { n: 1, unit: 'hours' }, machines: [null], percent: 90, chat: null }; },
    blanks: function() { return [{ id: 'every', kind: 'every', empty: 'how often' }, { id: 'machines', kind: 'machines', empty: 'which machines' },
      { id: 'percent', kind: 'number', empty: 'how full', min: 1, max: 100 }, { id: 'chat', kind: 'chat', empty: 'which chat' }]; },
    say: function() { return ['Every', ' ', 'every', ', check the disks on ', 'machines', '; if one is over ', 'percent', ' %, post to ', 'chat', '.']; },
    build: function(v) {
      var rec = blankAutomation();
      rec.name = 'Disk space warning';
      rec.trigger = schedTrigger(v.every);
      var steps = [];
      (v.machines || []).forEach(function(m) {
        var check = actionStep('disks', { warn_percent: v.percent || 90 }, 'Check the disks on ' + (m ? peerName(m) : 'this machine'));
        check.id = 's' + (steps.length + 1); check.peer = m; check.continue_on_error = true;
        steps.push(check);
        var tell = chatStep((m ? peerName(m) : 'This machine') + ': {{steps.' + check.id + '.output.over}} over ' + (v.percent || 90) + ' %.', chatTarget(v.chat),
          'Tell me about ' + (m ? peerName(m) : 'this machine'));
        tell.id = 's' + (steps.length + 1); tell.when = '{{steps.' + check.id + '.output.any_over}}'; tell.continue_on_error = true;
        steps.push(tell);
      });
      rec.steps = steps;
      return { rec: rec };
    } },
  { id: 'site', icon: 'globe', title: 'Tell me if my website goes down', desc: 'Opens your site every few minutes and posts to a chat if it fails.', uses: 'Schedule · actions.check_site · Condition · HTTP',
    avail: function() { return needsAction('check_site'); },
    values: function() { return { every: { n: 5, unit: 'minutes' }, url: '', chat: null }; },
    blanks: function() { return [{ id: 'every', kind: 'every', empty: 'how often' }, { id: 'url', kind: 'url', empty: 'which address' }, { id: 'chat', kind: 'chat', empty: 'which chat' }]; },
    say: function() { return ['Every', ' ', 'every', ', open ', 'url', '; if it’s down, post to ', 'chat', '.']; },
    build: function(v) {
      var rec = blankAutomation();
      rec.name = v.url ? 'Watch ' + hostOf(v.url) : 'Website watch';
      rec.trigger = schedTrigger(v.every);
      var a = actionStep('check_site', { url: v.url || '', timeout_secs: 10 }, v.url ? 'Open ' + hostOf(v.url) : 'Open my website'); a.id = 's1';
      var c = newStep('condition'); c.id = 's2'; c.name = 'Only if it’s down'; c.when = '{{steps.s1.output.down}}';
      var t = chatStep((v.url || 'The website') + ' is down.', chatTarget(v.chat), 'Post to ' + (chatName(v.chat) || 'the chat')); t.id = 's3';
      rec.steps = [a, c, t];
      return { rec: rec };
    } },
  { id: 'form', icon: 'chat', title: 'Post to a chat when a form is sent', desc: 'Your form calls a link; the message lands in your chat.', uses: 'Webhook · HTTP',
    values: function() { return { message: 'New form: {{trigger.body}}', chat: null }; },
    blanks: function() { return [{ id: 'message', kind: 'text', empty: 'the message' }, { id: 'chat', kind: 'chat', empty: 'which chat' }]; },
    say: function() { return ['When a form calls this automation’s web address, post ', 'message', ' to ', 'chat', '.']; },
    build: function(v) {
      var rec = blankAutomation();
      rec.name = 'Form to chat';
      rec.trigger = { kind: 'webhook' };
      var t = chatStep(v.message || '', chatTarget(v.chat), 'Post to ' + (chatName(v.chat) || 'the chat')); t.id = 's1';
      rec.steps = [t];
      return { rec: rec };
    } },
  { id: 'offline', icon: 'peer', title: 'Tell me when a machine goes offline', desc: 'Checks one of your machines every few minutes.', uses: 'Schedule · actions.peer_online · Condition · HTTP',
    avail: function() { return needsAction('peer_online'); },
    values: function() { return { every: { n: 5, unit: 'minutes' }, machine: undefined, chat: null }; },
    blanks: function() { return [{ id: 'every', kind: 'every', empty: 'how often' }, { id: 'machine', kind: 'machine', empty: 'which machine', peersOnly: true }, { id: 'chat', kind: 'chat', empty: 'which chat' }]; },
    say: function() { return ['Every', ' ', 'every', ', check ', 'machine', '; if it’s offline, post to ', 'chat', '.']; },
    build: function(v) {
      var rec = blankAutomation();
      var nm = v.machine ? peerName(v.machine) : 'a machine';
      rec.name = 'Is ' + nm + ' online?';
      rec.trigger = schedTrigger(v.every);
      var a = actionStep('peer_online', { peer: v.machine || '' }, 'Check ' + nm); a.id = 's1';
      var c = newStep('condition'); c.id = 's2'; c.name = 'Only if it’s offline'; c.when = '{{steps.s1.output.offline}}';
      var t = chatStep(nm + ' is offline.', chatTarget(v.chat), 'Post to ' + (chatName(v.chat) || 'the chat')); t.id = 's3';
      rec.steps = [a, c, t];
      return { rec: rec };
    } },
  { id: 'all', icon: 'term', title: 'Do the same thing on all my machines', desc: 'Run one script on each machine and see who succeeded.', uses: 'Manual · Script on each machine',
    values: function() { return { script: '', machines: [null] }; },
    blanks: function() { return [{ id: 'script', kind: 'script', empty: 'a script' }, { id: 'machines', kind: 'machines', empty: 'which machines' }]; },
    say: function() { return ['When I press Run, run ', 'script', ' on ', 'machines', '.']; },
    build: function(v) {
      var rec = blankAutomation();
      rec.name = 'On all my machines';
      rec.trigger = { kind: 'manual' };
      rec.steps = (v.machines || []).map(function(m, i) {
        var s = newStep('script'); s.id = 's' + (i + 1); s.peer = m; s.continue_on_error = true; s.timeout_secs = 600;
        s.name = 'Run it on ' + (m ? peerName(m) : 'this machine');
        s.params = { shell: '', script: v.script || '', cwd: '', env: {} };
        return s;
      });
      return { rec: rec };
    } }
];
function recipeById(id) { return RECIPES.filter(function(r) { return r.id === id; })[0]; }
function blankFilled(b, v) {
  var x = v[b.id];
  if (b.kind === 'machines') return Array.isArray(x) && x.length > 0;
  if (b.kind === 'machine') return x !== undefined;
  if (b.kind === 'chat') return !!(x && (x.url || x.secret));
  return x !== null && x !== undefined && x !== '';
}
function blankText(b, v) {
  var x = v[b.id];
  switch (b.kind) {
    case 'every': return everyText(x);
    case 'time': return timeText(x);
    case 'folder': return lastSeg(x) || x;
    case 'machines': return machineNames(x);
    case 'machine': return x ? peerName(x) : 'this machine';
    case 'number': return String(x);
    case 'chat': return chatName(x);
    case 'choice': return ((b.options || []).filter(function(o) { return o[0] === x; })[0] || [x, x])[1];
    case 'script': { var l = String(x || '').split('\n').filter(function(t) { return t.trim(); })[0] || ''; return l.length > 28 ? l.slice(0, 27) + '…' : l; }
    case 'url': return hostOf(x) || x;
    default: { var s = String(x); return s.length > 34 ? s.slice(0, 33) + '…' : s; }
  }
}
function recipeState() { return EDIT && EDIT.recipe; }
// Save or Run with blanks left (§X.10, §X.11): every blank still empty is
// marked, the line under the sentence says so, and the keyboard goes to the
// first one. The marks stay through redraws until the blanks are filled.
function markBlanks(press) {
  var R = recipeState();
  if (!R || !UI) return;
  if (press) R.showBlanks = true;
  var left = blanksLeft();
  if (!left) R.showBlanks = false;
  if (!R.showBlanks) return;
  var empty = [].slice.call(ROOT.querySelectorAll('.au-recipe-card .au-bl-empty'));
  var slot = ROOT.querySelector('.au-recipe-card .au-blankerr');
  if (!empty.length || !slot) return;
  empty.forEach(function(b) { b.setAttribute('aria-invalid', 'true'); });
  var err = UI.fieldError(empty[0], left === 1 ? 'Fill in this blank first.' : 'Fill in the ' + left + ' blanks first.', { into: slot, focus: !!press });
  empty.slice(1).forEach(function(b) { b.setAttribute('aria-describedby', err.id); });
}
function blanksLeft() {
  var R = recipeState(); if (!R) return 0;
  return R.def.blanks(R.values).filter(function(b) { return !blankFilled(b, R.values); }).length;
}
// Rebuild the record from the blanks (the name stays if the person changed it).
function rebuildRecipe() {
  var R = recipeState(); if (!R) return;
  var out = R.def.build(R.values);
  var keepName = R.autoName !== undefined && EDIT.rec.name !== R.autoName ? EDIT.rec.name : null;
  R.autoName = out.rec.name;
  out.rec.name = keepName || out.rec.name;
  EDIT.rec = Object.assign(blankAutomation(), out.rec);
  R.companion = out.companion || null;
  changed();
}

function recipeCard() {
  var R = recipeState();
  var blanks = R.def.blanks(R.values);
  var byId = {}; blanks.forEach(function(b) { byId[b.id] = b; });
  var sentence = h('div', { class: 'au-sentence' });
  R.def.say(R.values).forEach(function(part) {
    var b = byId[part];
    if (!b) { add(sentence, h('span', { class: 'au-word' }, part)); return; }
    var filled = blankFilled(b, R.values), open = R.open === b.id;
    add(sentence, h('button', { type: 'button', class: 'au-bl' + (filled ? '' : ' au-bl-empty') + (open ? ' au-bl-open' : ''), dataset: { blank: b.id },
      'aria-expanded': open ? 'true' : 'false', on: { click: function() { R.open = open ? null : b.id; R.browse = null; renderEditor(); } } },
      BLANK_ICONS[b.kind] ? ic(BLANK_ICONS[b.kind]) : null, filled ? blankText(b, R.values) : b.empty, ic('chev', 'au-bl-chev')));
  });
  var left = blanksLeft();
  var foot = h('div', { class: 'au-sentence-foot' },
    h('span', { class: 'au-left' }, h('span', { class: 'au-ldot' + (left ? '' : ' au-ldot-ok') }), left ? (left === 1 ? '1 blank left' : left + ' blanks left') : 'Ready to save'),
    EDIT.rec.trigger.kind === 'schedule' ? h('span', { class: 'au-next au-next-inline', 'aria-live': 'polite' }) : null);
  var card = h('div', { class: 'au-card au-recipe-card' }, sentence, foot, h('div', { class: 'au-blankerr' }));
  if (R.open && byId[R.open]) add(card, blankPanel(byId[R.open]));
  return card;
}
var BLANK_ICONS = { every: 'clock', time: 'clock', folder: 'folder', machines: 'peer', machine: 'peer', chat: 'chat', url: 'globe', script: 'term', choice: 'branch' };

// The picker under the sentence for one blank.
function blankPanel(b) {
  var R = recipeState(), v = R.values;
  var panel = h('div', { class: 'au-blankpanel' });
  function set(val, close) {
    v[b.id] = val;
    if (close) R.open = nextOpen(b.id);
    rebuildRecipe(); renderEditor(); previewSchedule();
    var nb = R.open && ROOT.querySelector('[data-blank="' + R.open + '"]');
    var first = ROOT.querySelector('.au-blankpanel input, .au-blankpanel select, .au-blankpanel textarea, .au-blankpanel button');
    if (R.open && first) first.focus(); else if (nb) nb.focus();
  }
  function done(label, get) { return btn(label || 'Done', 'au-primary', function() { var x = get(); if (x === undefined) return; set(x, true); }); }
  switch (b.kind) {
    case 'every': {
      var cur = v.every || { n: 1, unit: 'days' };
      var n = h('input', { class: 'au-in au-n', type: 'number', min: '1', value: String(cur.n), 'aria-label': 'Every how many' });
      var u = h('select', { class: 'au-in au-u', 'aria-label': 'Unit' }, ['minutes', 'hours', 'days', 'weeks'].map(function(x) { return h('option', { value: x, selected: cur.unit === x }, x); }));
      add(panel, h('div', { class: 'au-sched' }, h('span', null, 'Every'), n, u, done('Done', function() { var k = parseInt(n.value, 10); if (!(k >= 1)) { n.focus(); return undefined; } return { n: k, unit: u.value }; })));
      break;
    }
    case 'time': {
      var t = h('input', { class: 'au-in au-t', value: v.at || '', placeholder: 'HH:MM', 'aria-label': 'At (local time, HH:MM)' });
      add(panel, h('div', { class: 'au-sched' }, h('span', null, 'At'), t, done('Done', function() { return /^([01]?\d|2[0-3]):[0-5]\d$/.test(t.value.trim()) ? t.value.trim().replace(/^(\d):/, '0$1:') : (t.focus(), undefined); }),
        h('span', { class: 'au-dim au-small' }, 'Local time on the machine that runs it.')));
      break;
    }
    case 'number': {
      var num = h('input', { class: 'au-in au-n', type: 'number', min: String(b.min || 0), max: String(b.max || 100), value: v[b.id] == null ? '' : String(v[b.id]), 'aria-label': b.empty });
      add(panel, h('div', { class: 'au-sched' }, num, h('span', null, '%'), done('Done', function() { var k = Number(num.value); return k >= (b.min || 0) && k <= (b.max || 100) ? k : (num.focus(), undefined); })));
      break;
    }
    case 'text': case 'url': {
      var tx = h('input', { class: 'au-in' + (b.kind === 'url' ? ' au-mono' : ''), value: v[b.id] || '', placeholder: b.kind === 'url' ? 'https://example.com' : '', 'aria-label': b.empty });
      add(panel, h('div', { class: 'au-blankrow' }, tx, done('Done', function() {
        var s = tx.value.trim();
        if (!s) { tx.focus(); return undefined; }
        if (b.kind === 'url' && !/^https?:\/\//i.test(s)) s = 'https://' + s;
        return s;
      })));
      if (b.id === 'message') add(panel, h('div', { class: 'au-blankhint' }, 'Use {{trigger.body}} for what the form sent, or {{trigger.body.email}} for one field of it.'));
      break;
    }
    case 'script': {
      var ta = codeArea(v.script || '', 'au-bl-script', function() {}, { rows: 4, placeholder: 'echo "hello from $(hostname)"' });
      add(panel, ta, h('div', { class: 'au-blankrow au-blankrow-end' }, h('span', { class: 'au-dim au-small' }, 'Each machine runs it with its own default shell: sh on Linux, macOS and the Pi, PowerShell on Windows.'),
        done('Done', function() { return ta.value.trim() ? ta.value : (ta.focus(), undefined); })));
      break;
    }
    case 'choice': {
      var list = h('div', { class: 'au-optlist au-optlist-inline', role: 'menu' });
      b.options.forEach(function(o) {
        add(list, h('button', { type: 'button', role: 'menuitem', class: 'au-kindrow' + (v[b.id] === o[0] ? ' au-hl' : ''), on: { click: function() { set(o[0], true); } } },
          ic(o[0] === 'chat' ? 'chat' : 'check'), h('span', null, h('span', { class: 'au-kt' }, o[1].charAt(0).toUpperCase() + o[1].slice(1)))));
      });
      add(panel, arrowNav(list));
      break;
    }
    case 'machine': case 'machines': {
      var multi = b.kind === 'machines';
      var picked = multi ? (v[b.id] || []).slice() : null;
      var ms = machineList().filter(function(m) { return !(b.peersOnly && !m.id); });
      var ml = h('div', { class: 'au-optlist au-optlist-inline', role: multi ? 'group' : 'menu', 'aria-label': b.empty });
      if (!ms.length) add(ml, h('p', { class: 'au-dim au-small au-pad' }, b.peersOnly ? 'No other machines yet. Connect one in the Peers app first.' : 'No machines.'));
      ms.forEach(function(m) {
        if (multi) {
          var cb = h('input', { type: 'checkbox', checked: picked.indexOf(m.id) !== -1, on: { change: function() {
            var i = picked.indexOf(m.id); if (this.checked && i === -1) picked.push(m.id); if (!this.checked && i !== -1) picked.splice(i, 1);
          } } });
          add(ml, h('label', { class: 'au-kindrow au-checkrow' }, cb, h('span', { class: 'au-kt' }, m.id ? m.name : 'This machine')));
        } else {
          add(ml, h('button', { type: 'button', role: 'menuitem', class: 'au-kindrow' + (v[b.id] === m.id ? ' au-hl' : ''), on: { click: function() { set(m.id, true); } } },
            ic('peer'), h('span', null, h('span', { class: 'au-kt' }, m.id ? m.name : 'This machine'))));
        }
      });
      add(panel, arrowNav(ml));
      if (multi) add(panel, h('div', { class: 'au-blankrow au-blankrow-end' }, done('Done', function() { return picked.length ? picked : undefined; })));
      break;
    }
    case 'chat': {
      var cv = v.chat || {};
      var creds = ((STATE.vault && STATE.vault.entries) || []);
      var url = h('input', { class: 'au-in au-mono', value: cv.url || '', placeholder: 'https://hooks.slack.com/services/…', 'aria-label': 'The chat’s webhook address' });
      var urlRow = h('div', { class: 'au-blankrow' }, url, done('Use it', function() {
        var s = url.value.trim(); if (!/^https?:\/\//i.test(s)) { UI.fieldError(url, 'Paste the address your chat gave you. It starts with https://', { after: urlRow }); return undefined; }
        return { url: s };
      }));
      url.addEventListener('input', function() { UI.clearFieldError(url); });
      add(panel, h('div', { class: 'au-lbl' }, 'The chat’s webhook address'), urlRow);
      add(panel, h('div', { class: 'au-blankhint' }, 'In Slack, Discord or Teams, add an “incoming webhook” to a channel and paste its address here.'));
      if (creds.length) {
        var sel = h('select', { class: 'au-in', 'aria-label': 'Or a saved credential' }, h('option', { value: '' }, 'Choose a credential'),
          creds.map(function(c) { return h('option', { value: c.name, selected: cv.secret === c.name }, c.name); }));
        add(panel, h('div', { class: 'au-lbl au-lbl-gap' }, 'Or a saved credential that holds it'), h('div', { class: 'au-blankrow' }, sel, done('Use it', function() { return sel.value ? { secret: sel.value } : (sel.focus(), undefined); })));
      }
      break;
    }
    case 'folder': folderPanel(panel, b, set); break;
  }
  return panel;
}
function nextOpen(id) {
  var R = recipeState();
  var bl = R.def.blanks(R.values);
  var i = bl.map(function(b) { return b.id; }).indexOf(id);
  for (var k = 1; k <= bl.length; k++) { var b = bl[(i + k) % bl.length]; if (!blankFilled(b, R.values)) return b.id; }
  return null;
}
// Folder picker: automations.actions.browse on this machine (recipes).
function folderPanel(panel, b, set) {
  var R = recipeState();
  if (!R.browse || R.browse.blank !== b.id) R.browse = { blank: b.id, path: R.values[b.id] || '', data: null, err: null, q: '', peer: null };
  browseInto(panel, R.browse, function(path) { set(path, true); }, 'Use this folder', function() { return recipeState() === R && R.browse; });
}
// A folder browser in `panel`: B = {path, data, err, q, peer}; onUse(path); alive() says whether B is still shown.
function browseInto(panel, B, onUse, useLabel, alive) {
  var crumbs = h('div', { class: 'au-crumbs' });
  var search = h('input', { class: 'au-in', placeholder: 'Search this folder', 'aria-label': 'Search this folder', value: B.q,
    on: { input: function() { B.q = this.value; draw(); } } });
  var list = h('div', { class: 'au-optlist au-optlist-inline au-folders', role: 'listbox', 'aria-label': 'Folders' });
  var note = h('span', { class: 'au-dim au-small au-browse-note' });
  var use = btn(useLabel, 'au-primary', function() { if (B.data && !B.data.places) onUse(B.data.path); });
  arrowNav(list);
  add(panel, h('div', { class: 'au-tplsearch au-blanksearch' }, ic('search'), search), crumbs, list,
    h('div', { class: 'au-blankrow au-blankrow-end' }, note, use));
  function load(path) {
    B.path = path; B.data = null; B.err = null; B.q = ''; search.value = '';
    draw();
    call('actions', 'browse', { path: path || null }, function(r) {
      if (!alive() || alive() !== B) return;
      if (r && r.status === 'ok') B.data = r; else B.err = fail(r);
      draw();
    }, B.peer || null);
  }
  function draw() {
    clear(crumbs); clear(list);
    if (B.err) { add(list, h('p', { class: 'au-err au-pad', role: 'alert' }, B.err)); use.disabled = true; note.textContent = ''; }
    if (!B.data) { if (!B.err) add(list, h('p', { class: 'au-dim au-small au-pad' }, 'Loading…')); use.disabled = true; if (!B.err) return; }
    var d = B.data || { places: true, folders: [] };
    add(crumbs, h('button', { type: 'button', class: 'au-crumb', on: { click: function() { load(''); } } }, B.peer ? 'Places on ' + peerName(B.peer) : 'Places'));
    if (!d.places) {
      add(crumbs, h('span', { class: 'au-crumbsep', 'aria-hidden': 'true' }, '›'));
      add(crumbs, h('span', { class: 'au-crumb au-crumb-cur au-mono', title: d.path }, d.path));
      if (d.parent) add(crumbs, h('button', { type: 'button', class: 'au-btn au-btn-sm au-outline au-up', on: { click: function() { load(d.parent); } } }, ic('up'), 'Up'));
    }
    if (!B.data) return;
    var q = B.q.trim().toLowerCase();
    var fs = (d.folders || []).filter(function(f) { return !q || f.name.toLowerCase().indexOf(q) !== -1; });
    fs.forEach(function(f) {
      add(list, h('button', { type: 'button', role: 'option', class: 'au-kindrow au-folder', on: { click: function() { load(f.path); } } },
        ic('folder'), h('span', null, h('span', { class: 'au-kt' }, f.name))));
    });
    if (!fs.length) add(list, h('p', { class: 'au-dim au-small au-pad' }, d.places ? 'No places found.' : q ? 'No folder matches.' : 'No folders in here.'));
    var files = (d.files || []).length;
    note.textContent = d.places ? 'Pick a place to start.' : files + (files === 1 ? ' file' : ' files') + ' here' + (d.more ? ', and more' : '') + '.';
    use.disabled = !!d.places;
  }
  if (B.data || B.err) draw(); else load(B.path || '');
}

// ---- the sentence (automations.describe), for every automation

function refreshSentence() {
  if (!EDIT || recipeState()) return;
  debounce('sentence', function() {
    if (!EDIT) return;
    var mine = EDIT;
    call('automations', 'describe', { automation: deep(EDIT.rec) }, function(r) {
      if (EDIT !== mine) return;
      EDIT.sentence = fail(r) ? null : r.data;
      ROOT.querySelectorAll('.au-plain').forEach(fillSentence);
    });
  }, 300);
}
function fillSentence(el) {
  clear(el);
  var s = EDIT && EDIT.sentence;
  if (!s) { add(el, h('span', { class: 'au-dim' }, '…')); return; }
  (s.parts || []).forEach(function(p) {
    if (p.kind === 'text') add(el, p.text);
    else add(el, h('b', { class: p.kind === 'trigger' ? 'au-plain-t' : 'au-plain-s' }, p.text));
  });
}
function sentenceCard() { var el = h('div', { class: 'au-plain', 'aria-live': 'polite' }); fillSentence(el); return el; }

// ---- simple or full view, remembered per automation

var VIEW_KEY = 'automations-view-';
function readView(id) { try { return id ? window.localStorage.getItem(VIEW_KEY + id) : null; } catch (e) { return null; } }
function writeView(id, mode) { try { if (id) window.localStorage.setItem(VIEW_KEY + id, mode); } catch (e) {} }
function setMode(mode) { EDIT.mode = mode; writeView(EDIT.routeId, mode); renderEditor(); }

// The simple view: the sentence, the steps with Run up to here, Add step.
function renderSimple(ed) {
  if (recipeState()) add(ed, recipeCard());
  else add(ed, sentenceCard());
  add(ed, h('div', { class: 'au-sec-lbl nb-mlabel au-then' }, recipeState() ? 'What this makes' : 'Steps', info({ name: 'Steps', text: 'They run in order. A failed step stops the rest, unless it may fail.', details: [{ title: 'Saved as', value: 'steps (' + (EDIT.rec.steps || []).length + ')' }] })), stepsBlock());
  add(ed, h('div', { class: 'au-viewlink' }, h('button', { type: 'button', class: 'au-link', on: { click: function() { setMode('full'); } } }, 'Open the full editor')));
}

// ---- Run up to here: runs steps 1 to this one (for real), its result in the card

function tryStep(s, anchor) {
  if (!EDIT) return;
  if (recipeState() && blanksLeft()) { markBlanks(true); return; }
  var rec = EDIT.rec, kind = (rec.trigger || {}).kind;
  var n = rec.steps.map(function(x) { return x.id; }).indexOf(s.id) + 1;
  var title = n <= 1 ? 'Run step 1' : 'Run steps 1 to ' + n;
  var go_ = function(sample) {
    saveThen(function(id) {
      EDIT.tries[s.id] = { running: true };
      renderEditor();
      call('automations', 'run', { id: id, example: sample, until: s.id, watching: true }, function(r) {
        var e = fail(r);
        if (e) { EDIT.tries[s.id] = { err: e }; renderEditor(); return; }
        pollTry(id, s.id, r.data.id, Date.now() + 300000);
      });
    });
  };
  if (!needsExample(kind)) { headsUp(anchor, rec, s.id, function() { go_(null); }, { title: title, footer: 'Your changes are saved first.' }); return; }
  // Webhook and event automations start with the last real message; Change…
  // opens the example drawer instead.
  var withExample = function(example, from) {
    var change = h('button', { type: 'button', class: 'au-link', on: { click: function() {
      UI.closePop();
      exampleDrawer({ kind: kind, example: example, from: from, name: rec.name || 'Untitled automation', rec: rec, upTo: s.id, anchor: anchor,
        status: 'Your changes are saved first.', onRun: function(v) { go_(v); } });
    } } }, 'Change…');
    var fromEl = h('p', { class: 'au-from' }, h('span', null, from ? 'Starts with the last real ' + (kind === 'webhook' ? 'message' : 'event') + ', ' + relTime(from.started).replace(/^Yesterday/, 'yesterday') + '.' : 'Starts with an empty example.'), ' ', change);
    headsUp(anchor, rec, s.id, function() { go_(example); }, { title: title, footer: 'Your changes are saved first.', from: fromEl });
  };
  if (EDIT.routeId) lastTrigger(EDIT.routeId, kind, withExample); else withExample(blankExample(kind), null);
}
function pollTry(aid, sid, rid, until) {
  call('runs', 'get', { run: rid }, function(g) {
    if (!EDIT || EDIT.routeId !== aid) return;
    var e = fail(g);
    if (e) { EDIT.tries[sid] = { err: e }; renderEditor(); return; }
    var run = g.data;
    if ((run.status === 'running' || run.status === 'queued') && Date.now() < until) { setTimeout(function() { pollTry(aid, sid, rid, until); }, 400); return; }
    EDIT.tries[sid] = { run: run, at: Date.now() };
    EDIT.lastRun = run;
    renderEditor();
    var card = ROOT.querySelector('[data-step="' + sid + '"] .au-try');
    if (card) card.focus();
  });
}
function tryButton(s) {
  var t = EDIT.tries[s.id];
  var label = t && t.running ? 'Running…' : 'Run up to here';
  return h('button', { type: 'button', class: 'au-btn au-btn-sm au-outline au-trybtn', disabled: t && t.running ? true : null,
    'aria-label': label + ': ' + (s.name || KIND[s.kind].label), title: label,
    on: { click: function(e) { e.stopPropagation(); tryStep(s, this); } } },
    t && t.running ? h('span', { class: 'au-spin', 'aria-hidden': 'true' }) : ic('play'), h('span', { class: 'au-trylbl' }, label));
}
function tryResult(s) {
  var t = EDIT.tries[s.id];
  if (!t || t.running) return null;
  if (t.err) return h('div', { class: 'au-try au-try-bad', role: 'alert', tabindex: '-1' }, h('div', { class: 'au-try-head' }, h('span', { class: 'au-try-st au-try-st-bad' }, ic('close'), 'Couldn’t run it'), h('span', { class: 'au-meta' }, t.err)));
  var st = (t.run.steps || []).filter(function(x) { return x.id === s.id; })[0] || {};
  var ok = st.status === 'ok';
  var raw = !!EDIT.rawView[s.id];
  var head = h('div', { class: 'au-try-head' },
    ok ? h('span', { class: 'au-try-st au-try-st-ok' }, ic('check'), 'It worked')
      : st.status === 'skipped' ? h('span', { class: 'au-try-st' }, ic('chevr'), 'It didn’t run')
      : h('span', { class: 'au-try-st au-try-st-bad' }, ic('close'), 'It failed'),
    h('span', { class: 'au-meta', title: absTime(t.run.started) }, relTime(t.at) + ' · ' + duration(st.ms)),
    seg([['simple', 'Simple'], ['raw', 'Raw']], raw ? 'raw' : 'simple', 'Result view ' + s.id, function(v) { EDIT.rawView[s.id] = v === 'raw'; renderEditor(); }, 'au-seg-sm'),
    h('button', { type: 'button', class: 'au-link au-openrun', on: { click: function() { openRun(t.run.id); } } }, 'Open the run'));
  var box = h('div', { class: 'au-try' + (ok ? '' : ' au-try-bad'), tabindex: '-1' }, head);
  if (st.error) add(box, h('div', { class: 'au-try-err' }, st.error));
  var out = st.output;
  if (raw) { add(box, h('pre', { class: 'au-try-raw' }, JSON.stringify(out == null ? null : out, null, 2))); return box; }
  if (out && typeof out === 'object' && !Array.isArray(out)) {
    var tbl = h('div', { class: 'au-try-kv', role: 'table', 'aria-label': 'What came back' });
    var keys = Object.keys(out).filter(function(k) { return /^[A-Za-z0-9_-]+$/.test(k); });
    if (s.kind !== 'condition') keys = ['ms'].concat(keys.filter(function(k) { return k !== 'ms'; }));
    keys.forEach(function(k) {
      var v = k === 'ms' && !out.hasOwnProperty('ms') ? st.ms : out[k];
      var path = 'steps.' + s.id + (k === 'ms' && !out.hasOwnProperty('ms') ? '.ms' : '.output.' + k);
      var shown = k === 'ms' ? duration(v) : Array.isArray(v) ? (v.length ? v.map(showValue).join(', ') : 'none') : showValue(v);
      add(tbl, h('div', { class: 'au-try-row', role: 'row' },
        h('span', { class: 'au-try-k', role: 'cell' }, fieldLabel(path), key(path, fieldLabel(path), 'Refer to it as')),
        h('span', { class: 'au-try-v au-mono', role: 'cell', title: shown }, shown),
        h('span', { role: 'cell' }, h('button', { type: 'button', class: 'au-use', title: 'Copy {{' + path + '}} to paste into a later step', on: { click: function() {
          copyText('{{' + path + '}}');
          toast('Copied. Paste it into a later step, or pick “' + plainPath(path) + '” with the { } button.');
        } } }, ic('add'), 'Use'))));
    });
    add(box, tbl);
  } else if (out != null) add(box, h('pre', { class: 'au-try-raw' }, JSON.stringify(out, null, 2)));
  else if (ok) add(box, h('p', { class: 'au-dim au-small au-pad' }, 'It gave nothing back.'));
  if (ok || st.status === 'failed') add(box, h('p', { class: 'nb-help au-try-foot' }, 'This step and the ones before it ran for real. The result is kept as an example for the picker.'));
  return box;
}

// ---- Show details: Why / Last run / Saved as

// Field context while a step or the trigger renders its form.
var FIELD_CTX = null;
var WHY = {
  peer: 'Where the step runs. Pick another machine to run it there instead, for example a Pi in the garage.',
  shell: 'The program that runs the script: sh or bash on Linux and macOS, PowerShell on Windows, or Python.',
  script: 'What to run, one command per line. Example: df -h /',
  cwd: 'The folder the script starts in. Empty means the automation’s own work folder on that machine.',
  timeout_secs: 'How long it may take before it’s stopped. Example: 600 is ten minutes.',
  retries: 'Tries again after a failure, waiting 2, 4, 8… seconds. Good for a flaky network.',
  when: 'Skipped unless this is true. Example: {{steps.s1.output.down}}. False is false, 0, null, empty or "false".',
  continue_on_error: 'Lets the run go on when this step fails. The run still shows as failed.',
  url: 'The web address to call. Example: https://hooks.slack.com/services/…',
  method: 'GET reads, POST sends. Chat webhooks use POST.',
  env: 'Names and values the script can read, such as API_KEY. A value can be a credential.',
  concurrency: 'What happens if it starts while the last run is still going.',
  on_failure: 'Another automation to start when this one fails, for example one that posts to a chat.',
  app: 'The app that sends the event. Example: camera.',
  event: 'The event to wait for. Example: motion_begin.',
  'params.srcdir': 'The folder to zip, with everything in it. Example: /home/me/Documents',
  'params.destfile': 'The zip file to write. It must not exist yet; {{run.id}} makes every run’s name new.',
  'params.url': 'The address to open. Example: https://example.com',
  'params.timeout_secs': 'How long to wait for an answer before it counts as down. Example: 10.',
  'params.warn_percent': 'How full a disk may get before it counts as over. Example: 90.',
  'params.peer': 'The machine to check.',
  'params.path': 'The folder to list.'
};
function ctxValue(ctx, k) {
  if (!ctx) return undefined;
  var s = ctx.step;
  if (s) {
    if (/^params\./.test(k)) return ((s.params || {}).params || {})[k.slice(7)];
    if (s.hasOwnProperty(k) && k !== 'params') return s[k];
    return (s.params || {})[k];
  }
  if (ctx.obj) return ctx.obj[k];
  return undefined;
}
function lastRunValue(ctx, k) {
  var lr = EDIT && EDIT.lastRun;
  if (!lr || !ctx || !ctx.step) return null;
  var st = (lr.steps || []).filter(function(x) { return x.id === ctx.step.id; })[0];
  if (!st || st.status === 'pending' || (st.status === 'skipped' && !st.input)) return null;
  var vals = k.split(' · ').map(function(one) {
    if (one === 'peer') return st.peer ? peerName(st.peer) : 'this machine';
    if (st.input && typeof st.input === 'object') return /^params\./.test(one) ? (st.input.params || {})[one.slice(7)] : st.input[one];
    return undefined;
  }).filter(function(v) { return v !== undefined; });
  if (!vals.length) return null;
  return vals.map(showValue).join(' ') + ' · ' + (st.status === 'ok' ? 'worked' : st.status) + ' in ' + duration(st.ms) + ' · ' + relTime(lr.started);
}
function detRow(tag, content, extra) {
  return h('div', { class: 'au-det-row' }, h('span', { class: 'au-det-tag' }, tag), h('span', { class: 'au-det-v' }, content), extra || null);
}
function detBlock(k, hintText) {
  var rows = [];
  var why = hintText;
  if (k) k.split(' · ').slice().reverse().forEach(function(one) { if (WHY[one]) why = WHY[one]; });
  if (why) rows.push(detRow('Why', why));
  var last = k ? lastRunValue(FIELD_CTX, k) : null;
  if (last) rows.push(detRow('Last run', last));
  if (k) {
    var saved = k.split(' · ').map(function(one) {
      var v = ctxValue(FIELD_CTX, one);
      return one + (v !== undefined && v !== null && v !== '' && typeof v !== 'object' ? ': ' + JSON.stringify(v) : '');
    }).join(', ');
    rows.push(detRow('Saved as', h('code', null, saved), h('button', { type: 'button', class: 'au-link au-det-copy', on: { click: function() { copyText(k); toast('Copied ' + k + '.'); } } }, 'Copy')));
  }
  return rows.length ? h('div', { class: 'au-det au-hint' }, rows) : null;
}
// The goal a step came from (by what it is, not its name).
var GOAL_BY_CMD = { check_site: 'site', zip: 'zip', browse: 'browse', disks: 'disks', peer_online: 'online' };
function goalOf(s) {
  var p = s.params || {}, id = null;
  if (isAction(s)) id = GOAL_BY_CMD[p.cmd];
  else if (s.kind === 'http' && p.json && p.json.hasOwnProperty('content') && p.json.hasOwnProperty('text')) id = 'chat';
  else if (s.kind === 'http') id = 'http';
  else if (s.kind === 'script') id = 'script';
  else if (s.kind === 'condition') id = 'cond';
  return GOALS.filter(function(g) { return g.id === id; })[0] || null;
}
// The whole step: Does / Last run / Gives / Saved as.
function stepDetails(s) {
  var goal = goalOf(s);
  var rows = [detRow('Does', goal ? goal.desc : KIND[s.kind].desc)];
  var lr = EDIT.lastRun;
  var st = lr && (lr.steps || []).filter(function(x) { return x.id === s.id; })[0];
  if (st && st.status !== 'pending') rows.push(detRow('Last run', (STATUS[st.status] || [st.status])[0] + ' · ' + duration(st.ms) + ' · ' + relTime(lr.started)));
  var gives = st && st.output && typeof st.output === 'object' ? Object.keys(st.output) : (KNOWN_OUTPUT[s.kind] || []);
  if (gives.length) rows.push(detRow('Gives', gives.map(fieldLabel).join(', ')));
  rows.push(detRow('Saved as', h('code', null, s.id + ' · ' + s.kind)));
  return h('div', { class: 'au-det au-det-step au-hint' }, rows);
}

// ---- plain forms and summaries for the built-in actions (simple view)

var ACTION_FORMS = {
  check_site: [{ k: 'url', label: 'Web address', ph: 'https://example.com' }, { k: 'timeout_secs', label: 'Wait at most, seconds', num: true }],
  zip: [{ k: 'srcdir', label: 'Folder to zip', folder: true }, { k: 'destfile', label: 'Zip file to write', ph: '/home/me/Backups/docs-{{run.id}}.zip', folder: 'file' }],
  browse: [{ k: 'path', label: 'Folder', folder: true }],
  disks: [{ k: 'warn_percent', label: 'Warn when a disk is fuller than, %', num: true }],
  peer_online: [{ k: 'peer', label: 'Machine', peer: true }]
};
function isAction(s) { var p = s.params || {}; return s.kind === 'command' && p.lib === 'automations' && p.ctl === 'actions' && ACTION_FORMS[p.cmd]; }
function actionForm(s, i) {
  var p = s.params; if (!p.params) p.params = {};
  var out = [];
  ACTION_FORMS[p.cmd].forEach(function(f) {
    var fid = 'au-ap-' + s.id + '-' + f.k;
    var ctl;
    if (f.peer) {
      var peers = (STATE.catalog && STATE.catalog.peers) || [];
      ctl = h('select', { class: 'au-in', id: fid, dataset: { f: fid }, on: { change: function() { p.params[f.k] = this.value; changed(); } } },
        h('option', { value: '', selected: !p.params[f.k] }, peers.length ? 'Choose a machine' : 'No other machines yet'),
        peers.map(function(x) { return h('option', { value: x.id, selected: x.id === p.params[f.k] }, x.name || x.id); }));
    } else if (f.num) {
      ctl = h('input', { class: 'au-in au-mono au-numin', id: fid, type: 'number', value: p.params[f.k] == null ? '' : String(p.params[f.k]), dataset: { f: fid },
        on: { input: function() { var v = Number(this.value); p.params[f.k] = this.value === '' ? null : isNaN(v) ? this.value : v; changed(); } } });
    } else {
      ctl = textField(p.params, f.k, fid, { sources: sourcesFor(i), placeholder: f.ph || '' });
      if (f.folder) {
        var key_ = s.id + ':' + f.k;
        var open = EDIT.browseOpen === key_;
        ctl = [h('div', { class: 'au-blankrow' }, ctl, btn(open ? 'Close' : 'Browse…', 'au-outline', function() {
          EDIT.browseOpen = open ? null : key_; EDIT.browse = null; renderEditor();
        }, open ? null : 'folder'))];
        if (open) {
          var panel = h('div', { class: 'au-card au-browsecard' });
          if (!EDIT.browse) EDIT.browse = { path: f.folder === 'file' ? '' : (hasTpl(p.params[f.k]) ? '' : p.params[f.k] || ''), data: null, err: null, q: '', peer: s.peer || null };
          browseInto(panel, EDIT.browse, function(path) {
            p.params[f.k] = f.folder === 'file' ? joinPath(path, 'backup-{{run.id}}.zip') : path;
            EDIT.browseOpen = null; EDIT.browse = null; changed(); renderEditor();
          }, f.folder === 'file' ? 'Save the zip here' : 'Use this folder', function() { return EDIT && EDIT.browse; });
          ctl.push(panel);
        }
      }
    }
    out.push(field(f.label, 'params.' + f.k, ctl, fid));
  });
  if (s.peer) out.push(peerNote(s.peer));
  return out;
}
function plainSummary(s) {
  var p = s.params || {}, a = p.params || {};
  if (isAction(s)) {
    switch (p.cmd) {
      case 'check_site': return a.url || 'No address yet';
      case 'zip': return (a.srcdir || 'no folder yet') + '  →  ' + (a.destfile || 'nowhere yet');
      case 'browse': return a.path || 'No folder yet';
      case 'disks': return 'Warns above ' + (a.warn_percent == null ? 90 : a.warn_percent) + ' %' + (s.peer ? ' · on ' + peerName(s.peer) : '');
      case 'peer_online': return a.peer ? peerName(a.peer) : 'No machine yet';
    }
  }
  if (s.kind === 'http') return (p.url ? (p.method || 'GET') + ' ' + (wholeTemplate(p.url) ? plainPath(wholeTemplate(p.url)) : p.url) : 'No address yet') + (s.when ? ' · only if ' + (wholeTemplate(s.when) ? plainPath(wholeTemplate(s.when)) : s.when) : '');
  if (s.kind === 'condition') return 'Continue only if ' + (wholeTemplate(s.when) ? plainPath(wholeTemplate(s.when)) : s.when || '…');
  if (s.kind === 'script') return (s.peer ? 'On ' + peerName(s.peer) + ': ' : '') + (String(p.script || '').split('\n').filter(function(l) { return l.trim(); })[0] || 'No script yet');
  return stepSummary(s);
}

// A field whose whole value is one template shows a chip ("Open my website ›
// Answer") with ✕; clicking the chip goes back to the text and the picker.
function chipFor(wrap, input, b) {
  var chipBtn = h('button', { type: 'button', class: 'au-vchip', on: { click: function() { holder.hidden = true; input.classList.remove('au-chipped'); input.focus(); b.click(); } } });
  var x = h('button', { type: 'button', class: 'au-vchip-x', 'aria-label': 'Clear this value', title: 'Clear', on: { click: function(e) {
    e.stopPropagation(); input.value = ''; input.dispatchEvent(new Event('input', { bubbles: true })); sync(); input.focus();
  } } }, ic('close'));
  var holder = h('span', { class: 'au-vchipwrap', hidden: true }, chipBtn, x);
  function sync(force) {
    var p = wholeTemplate(input.value);
    if (p && (force || document.activeElement !== input)) {
      chipBtn.textContent = plainPath(p); chipBtn.title = '{{' + p + '}}';
      chipBtn.setAttribute('aria-label', plainPath(p) + '. Change it');
      holder.hidden = false; input.classList.add('au-chipped');
      if (force) chipBtn.focus();
    } else { holder.hidden = true; input.classList.remove('au-chipped'); }
  }
  input.addEventListener('blur', function() { setTimeout(function() { if (!POP || POP.button !== b) sync(); }, 0); });
  wrap.syncChip = sync;
  add(wrap, holder);
  setTimeout(sync, 0);
}

// ---------------------------------------------------------------- page keys

var TIMERS = {};
function debounce(k, f, ms) { clearTimeout(TIMERS[k]); TIMERS[k] = setTimeout(f, ms); }
// Escape closes the innermost thing open: the kit's popovers, drawers and
// menus handle their own; then this page's own popovers (the picker, Add step).
function onGlobalKey(e) {
  if (e.key !== 'Escape') return;
  if (POP) { closePop(true); }
}

// ---------------------------------------------------------------- start

// kit v1 "Older peers": on a Newbound older than the kit the page says so
// plainly. Its own styles stay, and Peers (where Newbound is updated) and All
// apps are one click away.
function tooOld() {
  if (ME.querySelector('.au-old')) return;
  ROOT.hidden = true;
  var d = document.createElement('div');
  d.className = 'au-old';
  d.setAttribute('role', 'alert');
  d.innerHTML = '<h1>Automations</h1><p>This app needs a newer Newbound on this device. Update Newbound in Peers.</p>'
    + '<p><a href="../peer/index.html">Open Peers</a> · <a href="../app/index.html">All apps</a></p>';
  ME.appendChild(d);
}
// A Newbound so old that its app.ui never calls uiReady: say so after 8 s
// rather than leave the page empty (and start anyway if it comes later).
me.ready = function() { setTimeout(function() { if (!UI) tooOld(); }, 8000); };
me.uiReady = function(ui) {
  // kit v1: an older Newbound's app.ui lacks the parts this page uses
  if (!(ui.version >= 5)) { tooOld(); return; }
  if (UI) return;
  UI = ui;
  var old = ME.querySelector('.au-old'); if (old) old.remove();
  ROOT.hidden = false;
  ROOT.style.display = 'flex';
  try { window.localStorage.removeItem(OLD_DETAILS_KEY); } catch (e) {}
  hookHeader();
  // After the connection bar's "Back online." (§X.19) the page loads again,
  // for whatever it missed, unless there are unsaved changes.
  document.addEventListener('nb-refresh', function() { if (!(EDIT && EDIT.dirty())) route(); });
  window.addEventListener('hashchange', onHash);
  window.addEventListener('beforeunload', function(e) { if (EDIT && EDIT.dirty()) { e.preventDefault(); e.returnValue = ''; } });
  document.addEventListener('keydown', onGlobalKey);
  subscribe('automations', 'run', onRunEvent);
  subscribe('automations', 'step_output', onStepOutput);
  loadCatalog(function() { route(); });
};
