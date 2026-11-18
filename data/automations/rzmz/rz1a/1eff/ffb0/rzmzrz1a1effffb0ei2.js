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
    if (k === 'class') e.className = v;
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
function add(e, c) {
  if (c == null || c === false) return;
  if (Array.isArray(c)) { c.forEach(function(x) { add(e, x); }); return; }
  e.appendChild(typeof c === 'object' ? c : document.createTextNode(String(c)));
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
// A technical name shown by the details switch (the Mind tab's .k).
function key(t) { return h('span', { class: 'au-k' }, t); }
// HTML-escape, only for the kit's own helpers that take HTML (snackbar, confirm).
function esc(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, function(c) {
    return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
  });
}
function toast(text) { if (UI) UI.snackbarMsg(esc(text)); }
function btn(label, cls, onclick, icon) {
  return h('button', { type: 'button', class: 'au-btn' + (cls ? ' ' + cls : ''), on: { click: onclick } }, icon ? ic(icon) : null, label);
}
function iconBtn(icon, label, onclick, cls) {
  return h('button', { type: 'button', class: 'au-btn au-iconbtn' + (cls ? ' ' + cls : ''), 'aria-label': label, title: label, on: { click: onclick } }, ic(icon));
}
function tgSwitch(checked, label, onchange, cls) {
  var input = h('input', { type: 'checkbox', checked: checked, 'aria-label': label, class: cls || null, on: { change: onchange } });
  return h('label', { class: 'au-tg', on: { click: function(e) { e.stopPropagation(); } } }, input, h('span'));
}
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
// Thu 19 Nov 2026, 12:00:04 — the absolute time, for title attributes.
function absTime(ms) {
  if (!ms) return '';
  var d = new Date(ms);
  return DAYS[d.getDay()] + ' ' + d.getDate() + ' ' + MONTHS[d.getMonth()] + ' ' + d.getFullYear() + ', ' + hm(d) + ':' + pad(d.getSeconds());
}
// 4 s ago · 12 min ago · 2 h ago · Yesterday 17:42 · Sun 03:00 · 12 Nov
function relTime(ms, now) {
  now = now || Date.now();
  var s = Math.round((now - ms) / 1000);
  if (s < 60) return Math.max(0, s) + ' s ago';
  if (s < 3600) return Math.floor(s / 60) + ' min ago';
  var d = new Date(ms), today = dayStart(new Date(now));
  if (ms >= today) return Math.floor(s / 3600) + ' h ago';
  if (ms >= today - 86400000) return 'Yesterday ' + hm(d);
  if (ms >= today - 6 * 86400000) return DAYS[d.getDay()] + ' ' + hm(d);
  return d.getDate() + ' ' + MONTHS[d.getMonth()];
}
// Today 18:00 · Tomorrow 02:30 · Fri 02:30 · 20 Nov 02:30
function nextTime(ms, now) {
  var d = new Date(ms), today = dayStart(new Date(now || Date.now()));
  if (ms < today + 86400000) return 'Today ' + hm(d);
  if (ms < today + 2 * 86400000) return 'Tomorrow ' + hm(d);
  if (ms < today + 7 * 86400000) return DAYS[d.getDay()] + ' ' + hm(d);
  return d.getDate() + ' ' + MONTHS[d.getMonth()] + ' ' + hm(d);
}
// Fri 20 Nov 02:30 — the schedule preview.
function dayTime(ms) { var d = new Date(ms); return DAYS[d.getDay()] + ' ' + d.getDate() + ' ' + MONTHS[d.getMonth()] + ' ' + hm(d); }
// 0.6 s · 8.1 s · 42 s · 3 min 20 s · 1 h 5 min
function duration(ms) {
  if (ms == null || ms < 0) return '—';
  if (ms < 10000) return (ms / 1000).toFixed(1) + ' s';
  var s = Math.round(ms / 1000);
  if (s < 60) return s + ' s';
  if (s < 3600) return Math.floor(s / 60) + ' min' + (s % 60 ? ' ' + (s % 60) + ' s' : '');
  return Math.floor(s / 3600) + ' h' + (Math.floor(s / 60) % 60 ? ' ' + (Math.floor(s / 60) % 60) + ' min' : '');
}

// ---------------------------------------------------------------- status chips

// Status is always icon + word (never colour alone).
var STATUS = {
  ok: ['OK', 'check'], failed: ['Failed', 'close'], running: ['Running', null], queued: ['Queued', 'more'],
  skipped: ['Skipped', 'chevr'], cancelled: ['Cancelled', 'stop'], pending: ['Pending', 'more']
};
function chip(status) {
  var s = STATUS[status] || [status || '?', 'info'];
  return h('span', { class: 'au-st au-st-' + (STATUS[status] ? status : 'queued') },
    s[1] ? ic(s[1]) : h('span', { class: 'au-spin', 'aria-hidden': 'true' }), s[0]);
}

// ---------------------------------------------------------------- the details switch

// One switch shows hints (.au-hint) and technical names (.au-k). The titlebar
// one is the page's, remembered per browser; a dialog's own switch starts in
// the page's state and governs only that dialog (forgotten on close).
var DETAILS_KEY = 'automations-showdetails';
function readDetails() { try { return window.localStorage.getItem(DETAILS_KEY) === '1'; } catch (e) { return false; } }
function writeDetails(on) { try { window.localStorage.setItem(DETAILS_KEY, on ? '1' : '0'); } catch (e) {} }
function setDetails(on) {
  ROOT.classList.toggle('au-details', on);
  ROOT.querySelector('.titlebar .au-details-in').checked = on;
}
function detailsSwitch(scope) {
  // a dialog's switch, for its .au-dlg-head
  var on = ROOT.classList.contains('au-details');
  scope.classList.toggle('au-details', on);
  var input = h('input', { type: 'checkbox', class: 'au-details-in', checked: on, 'aria-label': 'Show details',
    on: { change: function() { scope.classList.toggle('au-details', input.checked); } } });
  return h('label', { class: 'au-helpsw', title: 'Show short explanations and the technical names used in {{…}} templates' },
    'Show details ', h('span', { class: 'au-tg' }, input, h('span')));
}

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
    if (e) toast(e); else STATE.catalog = r.data;
    if (cb) cb();
  });
}

// ---------------------------------------------------------------- routing

// #  #new  #new/<starter>  #edit/<id>  #runs  #runs/<run id>  #credentials  #connections
var TABS = ['automations', 'runs', 'credentials', 'connections'];
function parseHash() {
  var p = location.hash.replace(/^#/, '').split('/');
  var r = { tab: 'automations' };
  if (p[0] === 'new') { r.view = 'edit'; r.starter = p[1] || null; }
  else if (p[0] === 'edit' && p[1]) { r.view = 'edit'; r.id = p[1]; }
  else if (TABS.indexOf(p[0]) !== -1) { r.tab = p[0]; if (p[0] === 'runs' && p[1]) r.run = p[1]; }
  return r;
}
function go(hash) { if (location.hash !== hash) location.hash = hash; else route(); }
var lastHash = null, ignoreHash = false;
function onHash() {
  if (ignoreHash) { ignoreHash = false; return; }
  var next = parseHash();
  // Leaving an editor with unsaved changes asks first.
  if (EDIT && EDIT.dirty() && !(next.view === 'edit' && (next.id || null) === (EDIT.routeId || null))) {
    var back = lastHash;
    var target = location.hash;
    ignoreHash = true;
    location.hash = back || '';
    UI.confirm({ title: 'Leave without saving?', text: esc('Your changes to ' + (EDIT.rec.name || 'this automation') + ' are not saved.'),
      ok: 'Leave', cancel: 'Stay', cb: function(yes) { if (yes) { EDIT.discard(); go(target || '#'); } } });
    return;
  }
  route();
}
function route() {
  lastHash = location.hash;
  var r = STATE.route = parseHash();
  ROOT.querySelectorAll('.navbar-tab').forEach(function(t) {
    var on = t.dataset.tab === r.tab;
    t.classList.toggle('selected', on);
    t.setAttribute('aria-selected', on ? 'true' : 'false');
  });
  ROOT.querySelectorAll('.tab-content').forEach(function(t) { t.classList.toggle('selected', t.classList.contains('au-tab-' + r.tab)); });
  closeRunPanel(true);
  if (r.tab === 'automations') { if (r.view === 'edit') openEditor(r); else { EDIT = null; showList(); } }
  else EDIT = null;
  if (r.tab === 'runs') showRuns(r);
  if (r.tab === 'credentials') showCredentials();
  if (r.tab === 'connections') showConnections();
}
function tabView(tab) { return ROOT.querySelector('.au-tab-' + tab + ' .au-view'); }

// A section heading: 19px title + mono count + one dim line (Security's).
function sectionHead(title, count, desc, actions, extra) {
  return h('div', { class: 'au-head' },
    h('div', { class: 'au-head-left' },
      h('div', { class: 'au-head-title' }, h('h2', { class: 'au-h2' }, title),
        count == null ? null : h('span', { class: 'au-count' }, String(count)), extra || null),
      desc ? h('p', { class: 'au-desc au-hint' }, desc) : null),
    actions ? h('div', { class: 'au-head-actions' }, actions) : null);
}

// Row keyboard: Enter or Space opens, like Security's rows.
function rowKeys(row, open) {
  row.addEventListener('click', open);
  row.addEventListener('keydown', function(e) {
    if (e.target !== row) return;
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); open(e); }
  });
}

// ---------------------------------------------------------------- menus

// A ⋮ menu through the kit's ui.popup (non-modal), right-aligned under its
// button, keyboard-driven: ↑ ↓ move, Enter picks, Esc closes.
var MENU = null;
function closeMenu(refocus) {
  if (!MENU) return;
  var m = MENU; MENU = null;
  try { UI.closePopup(m.data); } catch (x) { m.el.style.display = 'none'; }
  m.el.remove();
  if (refocus && m.button) m.button.focus();
}
function openMenu(button, items) {
  closeMenu();
  var el = h('div', { class: 'au-menu', role: 'menu' });
  items.forEach(function(it) {
    if (it === '-') { add(el, h('div', { class: 'au-msep', role: 'separator' })); return; }
    add(el, h('button', { type: 'button', role: 'menuitem', class: 'au-mi' + (it.danger ? ' au-mi-danger' : ''), disabled: it.disabled,
      on: { click: function(e) { e.stopPropagation(); closeMenu(); it.run(); } } }, ic(it.icon), it.label));
  });
  el.style.display = 'none';
  ROOT.appendChild(el);
  var r = button.getBoundingClientRect();
  el.style.display = 'block'; el.style.visibility = 'hidden';
  var w = el.offsetWidth;
  el.style.display = 'none'; el.style.visibility = '';
  var data = { selector: el, clientX: Math.max(8, r.right - w), clientY: r.bottom + 4, close: function() { if (MENU && MENU.el === el) MENU = null; el.remove(); } };
  MENU = { el: el, data: data, button: button };
  button.setAttribute('aria-expanded', 'true');
  data.close = (function(c) { return function() { button.setAttribute('aria-expanded', 'false'); c(); }; })(data.close);
  UI.popup(data);
  var first = el.querySelector('.au-mi:not([disabled])');
  if (first) first.focus();
  el.addEventListener('keydown', function(e) {
    var list = [].slice.call(el.querySelectorAll('.au-mi:not([disabled])'));
    var i = list.indexOf(document.activeElement);
    if (e.key === 'ArrowDown') { e.preventDefault(); list[(i + 1) % list.length].focus(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); list[(i - 1 + list.length) % list.length].focus(); }
    else if (e.key === 'Escape' || e.key === 'Tab') { e.preventDefault(); closeMenu(true); }
  });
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
  if (!STATE.list) add(clear(view), h('p', { class: 'au-desc' }, 'Loading…'));
  loadList(function(err) {
    if (STATE.route.tab !== 'automations' || STATE.route.view) return;
    if (err && !STATE.list) { clear(view); add(view, h('p', { class: 'au-err', role: 'alert' }, err)); return; }
    renderList();
  });
}

function renderList() {
  var view = clear(tabView('automations'));
  var list = STATE.list || [];
  if (!list.length) { renderEmpty(view); return; }
  add(view, sectionHead('Automations', list.length, 'Steps that run on this machine or your other machines when something happens.',
    btn('New automation', 'au-primary', function() { go('#new'); }, 'add')));
  var table = h('div', { class: 'au-table au-alist', role: 'table', 'aria-label': 'Automations' },
    h('div', { class: 'au-thead', role: 'row' },
      h('span', { role: 'columnheader' }, 'Name'), h('span', { role: 'columnheader' }, 'Trigger'),
      h('span', { role: 'columnheader' }, 'Last run'), h('span', { role: 'columnheader', class: 'au-c-next' }, 'Next run'),
      h('span', { role: 'columnheader' }, 'On'), h('span')));
  var now = Date.now();
  list.slice().sort(function(a, b) { return String(a.name).toLowerCase() < String(b.name).toLowerCase() ? -1 : 1; })
    .forEach(function(a) { add(table, listRow(a, now)); });
  add(view, table);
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
  var dot = a.arm_error ? 'err' : a.enabled ? 'on' : 'off';
  var more = iconBtn('more', 'More: ' + a.name, function(e) {
    e.stopPropagation();
    openMenu(more, [
      { label: 'Run now', icon: 'play', run: function() { runNow(a); } },
      { label: 'Edit', icon: 'edit', run: function() { go('#edit/' + a.id); } },
      { label: 'Duplicate', icon: 'dup', run: function() { duplicate(a.id); } },
      '-',
      { label: 'Delete…', icon: 'delete', danger: true, run: function() { removeAutomation(a); } }
    ]);
  }, 'au-more');
  more.setAttribute('aria-haspopup', 'menu');
  var row = h('div', { class: 'au-row', role: 'row', tabindex: '0', 'aria-label': a.name },
    h('span', { class: 'au-dot au-dot-' + dot, title: a.arm_error ? a.arm_error : a.enabled ? 'On' : 'Off' }),
    h('div', { class: 'au-cell au-c-name' },
      h('div', { class: 'au-name au-ell', title: a.name }, a.name || 'Untitled automation', key(a.id)),
      a.arm_error ? h('div', { class: 'au-sub au-ell au-errtext', title: a.arm_error }, a.arm_error)
        : a.description ? h('div', { class: 'au-sub au-ell', title: a.description }, a.description) : null),
    h('div', { class: 'au-cell au-c-trig au-trig au-ell', title: a.trigger }, a.trigger),
    last, next,
    tgSwitch(a.enabled, (a.name || 'Automation') + (a.enabled ? ' is on' : ' is off'), function() { setEnabled(a, this); }),
    more);
  rowKeys(row, function() { go('#edit/' + a.id); });
  return row;
}

function setEnabled(a, input) {
  var on = input.checked;
  input.disabled = true;
  call('automations', 'set_enabled', { id: a.id, enabled: on }, function(r) {
    input.disabled = false;
    var e = fail(r);
    if (e) { input.checked = !on; toast(e); return; }
    input.setAttribute('aria-label', (a.name || 'Automation') + (on ? ' is on' : ' is off'));
    showList();
  });
}

function runNow(a) {
  call('automations', 'run_now', { id: a.id, data: null }, function(r) {
    var e = fail(r);
    if (e) { toast(e); return; }
    var run = r.data;
    UI.snackbar({ message: esc('Started ' + (a.name || 'the automation') + '.'), actionText: 'Open', actionHandler: function() { openRun(run.id); } });
    showList();
  });
}

function duplicate(id) {
  call('automations', 'duplicate', { id: id }, function(r) {
    var e = fail(r);
    if (e) { toast(e); return; }
    toast('Duplicated as ' + ((r.data && r.data.name) || 'a copy') + '.');
    if (STATE.route.view === 'edit') go('#edit/' + r.data.id); else showList();
  });
}

function removeAutomation(a, after) {
  UI.confirm({ title: 'Delete automation?',
    text: '<b>' + esc(a.name || 'Untitled automation') + '</b> and its run history are deleted. This can’t be undone.',
    ok: 'Delete', cancel: 'Cancel', cb: function(yes) {
      if (!yes) return;
      call('automations', 'delete', { id: a.id, delete_runs: true }, function(r) {
        var e = fail(r);
        if (e) { toast(e); return; }
        toast('Deleted ' + (a.name || 'the automation') + '.');
        if (after) after(); else showList();
      });
    } });
}

// ---------------------------------------------------------------- empty state

var APPICON = '<svg class="au-empty-icon" viewBox="0 0 64 64" aria-hidden="true"><rect x=".5" y=".5" width="63" height="63" rx="15.5" fill="#1f242a" stroke="#3b4550"/><g transform="translate(8 8) scale(1.5)" fill="none" stroke="#d96ba0" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12a11 11 0 0 1 20-4m0-5v5h-5M26 20A11 11 0 0 1 6 24m0 5v-5h5m6-18-7 12h6l-1 8 8-13h-7Z"/></g></svg>';
function renderEmpty(view) {
  var icon = h('div'); icon.innerHTML = APPICON; // our own constant, not data
  add(view, h('div', { class: 'au-empty' },
    icon.firstChild,
    h('h2', { class: 'au-h2' }, 'No automations yet'),
    h('p', { class: 'au-desc' }, 'An automation runs steps on this machine or your other machines when something happens.'),
    btn('New automation', 'au-primary', function() { go('#new'); }, 'add'),
    h('div', { class: 'au-starters-lbl' }, 'Or start from'),
    h('div', { class: 'au-starters' }, STARTERS.map(function(s) {
      return h('button', { type: 'button', class: 'au-starter', on: { click: function() { go('#new/' + s.id); } } },
        h('span', { class: 'au-starter-ic' }, ic(s.icon)), h('span', { class: 'au-starter-t' }, s.title), h('span', { class: 'au-starter-m' }, s.meta));
    }))));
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
  { id: 'disks', icon: 'peer', title: 'Check disk space on all my machines', meta: 'Schedule · Script on each machine', make: function() {
    var machines = [{ id: null, name: 'this machine' }].concat(((STATE.catalog && STATE.catalog.peers) || []).map(function(p) { return { id: p.id || p.uuid, name: p.name || p.id || p.uuid }; }));
    return { name: 'Disk space check', description: '', enabled: true,
      trigger: { kind: 'schedule', every: { n: 6, unit: 'hours' } },
      steps: machines.map(function(m, i) {
        return { id: 's' + (i + 1), name: 'Check ' + m.name, kind: 'script', peer: m.id, when: null, continue_on_error: true, retries: 0, timeout_secs: 60,
          params: { shell: '', script: 'df -h /', cwd: '', env: {} } };
      }) };
  } }
];

// ---------------------------------------------------------------- (later phases)
var EDIT = null;
function openEditor(r) { add(clear(tabView('automations')), h('p', { class: 'au-desc' }, 'The editor comes in the next phase.')); }
function showRuns() { add(clear(tabView('runs')), h('p', { class: 'au-desc' }, 'Runs come in a later phase.')); }
function showCredentials() { add(clear(tabView('credentials')), h('p', { class: 'au-desc' }, 'Credentials come in a later phase.')); }
function showConnections() { add(clear(tabView('connections')), h('p', { class: 'au-desc' }, 'Connections come in a later phase.')); }
function openRun(id) { go('#runs/' + id); }
function closeRunPanel() {}
function onRunEvent() { if (STATE.route.tab === 'automations' && !STATE.route.view) debounce('list', showList, 300); }
function onStepOutput() {}
function onGlobalKey() {}
var TIMERS = {};
function debounce(k, f, ms) { clearTimeout(TIMERS[k]); TIMERS[k] = setTimeout(f, ms); }

// ---------------------------------------------------------------- start

me.uiReady = function(ui) {
  UI = ui;
  ROOT.style.display = 'flex';
  var sw = ROOT.querySelector('.titlebar .au-details-in');
  setDetails(readDetails());
  sw.addEventListener('change', function() { setDetails(sw.checked); writeDetails(sw.checked); });
  ROOT.querySelectorAll('.navbar-tab').forEach(function(t) {
    t.addEventListener('click', function(e) { e.preventDefault(); go(t.dataset.tab === 'automations' ? '#' : '#' + t.dataset.tab); });
  });
  window.addEventListener('hashchange', onHash);
  window.addEventListener('beforeunload', function(e) { if (EDIT && EDIT.dirty()) { e.preventDefault(); e.returnValue = ''; } });
  document.addEventListener('keydown', onGlobalKey);
  subscribe('automations', 'run', onRunEvent);
  subscribe('automations', 'step_output', onStepOutput);
  loadCatalog(function() { route(); });
};
