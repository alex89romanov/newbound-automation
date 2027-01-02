// Automations: what a person does on the page, as tasks Newbound's kit-move
// suite (mraiser/newbound tools/kitmove) clicks through. Each task names the
// ledger features it proves (ledgers/automations.json). Tasks find things by
// role and visible name, never by class, so they run unchanged before and
// after the move onto the kit. A task that changes the device gets a group of
// its own (fresh sandboxes).
//
// Run from a Newbound checkout:
//   KITMOVE_APP_DIRS=<this folder> python3 tools/kitmove/kitmove.py run automations

import { pathToFileURL } from 'node:url';
import { join } from 'node:path';

const core = process.env.KITMOVE_CORE_APPS;
const { themeGroups, themeTasks } = await import(pathToFileURL(join(core, 'themes.mjs')).href);

const CORE = ['app', 'dev', 'security'];
const { ownui, ...themeRules } = themeGroups;

export const groups = {
  main: { A: { apps: CORE } },
  // each of these changes the device, so it gets a device of its own
  list: { A: { apps: CORE } },
  editor: { A: { apps: CORE } },
  runs: { A: { apps: CORE } },
  keys: { A: { apps: CORE } },
  vault: { A: { apps: CORE } },
  slots: { A: { apps: CORE } },
  recipes: { A: { apps: CORE } },
  views: { A: { apps: CORE } },
  picker: { A: { apps: CORE } },
  usedby: { A: { apps: CORE } },
  // the kit move's own (AUT-1 R3–R4, the audit's search and inline delete)
  headsup: { A: { apps: CORE } },
  example: { A: { apps: CORE } },
  search: { A: { apps: CORE } },
  remove: { A: { apps: CORE } },
  // errors shown where they happened, not in toasts (a follow-up of the move)
  errors: { A: { apps: CORE } },
  ...themeRules,
};

const PAGE = '/automations/index.html';
const SAY_HELLO = { name: 'Say hello', description: 'd', steps: [{ id: 's1', name: 'Device id', kind: 'command', params: { lib: 'app', ctl: 'app', cmd: 'deviceid' } }] };

// The kit move renames a few things; tasks accept both names, so the same task
// runs before and after. Before: the page's own tab row (role tab, "Automations"
// first), a Show details checkbox, "On" switches named "<name> is on", the
// "Leave without saving?" pop-up. On the kit: app:header's tabs (buttons in
// its "Sections" nav, "All" first), its Show details switch, an Active switch
// named by its row, the unsaved-changes banner.
const TAB_OLD = { All: 'Automations' };
async function tab(t, name) {
  if (await t.has('tab', TAB_OLD[name] || name)) return ['tab', TAB_OLD[name] || name];
  return ['button', name];
}
async function clickTab(t, name, opts) { const [r, n] = await tab(t, name); await t.click(r, n, opts); }
async function onPage(t) {
  await t.until(async () => (await t.has('tab', 'Automations')) || (await t.has('button', 'All')) || (await t.has('link', 'Automations')), 'the page is up', 10000);
}
// Show details: the page's checkbox before, the header's switch on the kit
async function detailsRole(t) { return (await t.has('checkbox', 'Show details')) ? 'checkbox' : 'switch'; }
// Save with blanks left: before the move the page's Save is disabled; on the
// kit (v1.15) it never looks disabled, and pressing it marks every empty blank,
// says so under the sentence and puts the keyboard on the first one.
async function saveWaits(t) {
  if ((await t.state('button', 'Save')).disabled) return true;
  await t.click('button', 'Save', { settle: 800, force: true });
  return t.eval(`(()=>{const e=[...document.querySelectorAll('.au-bl-empty')]; return e.length>0 && e.every(b=>b.getAttribute('aria-invalid')==='true') && document.activeElement===e[0] && /Fill in (this blank|the \\d+ blanks) first\\./.test(document.body.innerText);})()`);
}
async function saveReady(t) {
  return !(await t.state('button', 'Save')).disabled && (await t.eval(`/Ready to save/.test(document.body.innerText) && !document.querySelector('.au-bl[aria-invalid="true"]')`));
}
// an automation's on/off switch in the list
async function onSwitch(t, name) { return (await t.has('checkbox', name + ' is on')) ? ['checkbox', name + ' is on'] : ['switch', name]; }

// Alex's picks (Dec 29): a schedule automation, and what counts as a technical
// name shown inline: a visible mono word on the page that is an ID or a saved
// key, outside an ⓘ, a field, a code block and the Saved-as lines.
const NIGHTLY = { name: 'Nightly check', description: 'd', enabled: true, trigger: { kind: 'schedule', every: { n: 1, unit: 'days' }, at: '02:00' },
  steps: [{ id: 's1', name: 'Device id', kind: 'command', params: { lib: 'app', ctl: 'app', cmd: 'deviceid' } }] };
const MON = '(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)';
function inlineNames(id) {
  return `(()=>{const bad=[]; const skip='.nb-info-pop,.au-det,pre,input,textarea,select,option,code,.au-code,.nb-hdr';
    for (const el of document.querySelectorAll('body *')) {
      if (el.children.length || el.closest(skip)) continue;
      const tx=(el.textContent||'').trim(); if (!tx || !el.getClientRects().length) continue;
      const cs=getComputedStyle(el); if (cs.visibility==='hidden' || !/mono/i.test(cs.fontFamily)) continue;
      if (tx===${JSON.stringify(id)} || /^(enabled|trigger|steps|cron|match|env|headers|query|body|transport|url|command|args|cwd|kind|value|note|s\\d+)$/.test(tx) || /^(steps|trigger|auth|args)\\./.test(tx) || /^[a-z0-9]{20}$/.test(tx)) bad.push(tx);
    } return [...new Set(bad)];})()`;
}
async function home(t, hash = '', opts = {}) {
  await t.open(PAGE + hash, { settle: 2000, ...opts });
  if (await t.has('button', 'Not now')) await t.click('button', 'Not now');
  await onPage(t);
}

// Call an automations command from the page, as the page's own call() does
// (app/exec with the command's record id). Only for setting a task up.
async function exec(t, ctl, cmd, args) {
  return t.eval(`(async()=>{
    const ctls=(await fetch('/app/read?lib=automations&id=controls').then(r=>r.json())).data.list;
    const cid=ctls.find(c=>c.name===${JSON.stringify(ctl)}).id;
    const rec=await fetch('/app/read?lib=automations&id='+cid).then(r=>r.json());
    const id=rec.data.cmd.find(c=>c.name===${JSON.stringify(cmd)}).id;
    const b='lib=automations&id='+id+'&args='+encodeURIComponent(JSON.stringify(${JSON.stringify(args)}));
    return await fetch('/app/exec',{method:'POST',headers:{'content-type':'application/x-www-form-urlencoded'},body:b}).then(r=>r.json());
  })()`);
}
const save = async (t, rec) => {
  const r = await exec(t, 'automations', 'save', { automation: JSON.stringify(rec) });
  t.expect(r && r.status === 'ok', 'setup: save failed: ' + JSON.stringify(r).slice(0, 200));
  return r.data;
};
const list = async (t) => (await exec(t, 'automations', 'list', {})).data || [];
const runs = async (t) => (await exec(t, 'runs', 'list', { automation: '', status: '', limit: 50, before: '' })).data;


// A page load of its own (a new query string), so a draft left open by the
// step before never asks "Leave without saving?".
let LOADS = 0;
const fresh = (t, hash = '') => home(t, '?load' + (++LOADS) + hash);

// How a piece of text looks, for the checks a person makes by eye ("in red",
// "gray"), read from the computed style so they hold for any theme. `pick`
// finds the element in the page (a function body over __km).
const LOOK = `
  // rgb(…) gives 0–255; color(srgb …), which color-mix() computes to, gives 0–1
  const rgb = (c) => { const n = (c.match(/[\\d.]+/g) || [0, 0, 0, 0]).map(Number); return /^color\\(srgb /.test(c) ? n.map((v, i) => i < 3 ? v * 255 : v) : n; };
  const lum = ([r, g, b]) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const ground = (el) => { for (let e = el; e; e = e.parentElement) { const c = rgb(getComputedStyle(e).backgroundColor); if (c.length < 4 || c[3] > 0.5) return c; } return [255, 255, 255]; };
  const look = (el) => {
    const c = rgb(getComputedStyle(el).color), bg = ground(el);
    let a = c.length > 3 ? c[3] : 1;
    for (let e = el; e; e = e.parentElement) a *= Number(getComputedStyle(e).opacity);
    const seen = [0, 1, 2].map((i) => c[i] * a + bg[i] * (1 - a));
    const l1 = lum(seen), l2 = lum(bg);
    return { rgb: seen.map(Math.round), contrast: (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05),
      red: seen[0] > seen[1] + 40 && seen[0] > seen[2] + 40 };
  };
  // the element that holds exactly this text (the label inside a button)
  const holder = (root, text) => [root, ...root.querySelectorAll('*')].reverse().find((e) => e.textContent.trim() === text) || root;
`;
const look = (t, pick) => t.eval(`(()=>{${LOOK} const el=(()=>{${pick}})(); return el ? look(el) : null;})()`);

export const tasks = [
  // ---------------------------------------------------------------- read-only
  {
    id: 'start', group: 'main', features: ['AUTO-07', 'AUTO-08', 'AUTO-L01'],
    title: 'With no automations, the page starts on What should happen? with the six recipes',
    run: async (t) => {
      await home(t);
      await t.find('heading', 'What should happen?');
      await t.find('button', 'When: choose a moment');
      await t.find('button', 'Then: choose what to do');
      for (const r of ['Back up a folder every night', 'Warn me when a disk is almost full', 'Tell me if my website goes down',
        'Post to a chat when a form is sent', 'Tell me when a machine goes offline', 'Do the same thing on all my machines']) {
        await t.find('button', new RegExp('^' + r));
      }
      await t.find('button', 'Open the full editor');
      for (const name of ['All', 'Runs', 'Credentials', 'Connections']) { const [r, n] = await tab(t, name); await t.find(r, n); }
      await t.find(await detailsRole(t), 'Show details');
      await t.shot('start', { full: true });
    },
  },
  {
    id: 'tabs', group: 'main', features: ['AUTO-37', 'AUTO-42', 'AUTO-44', 'AUTO-L01'],
    title: 'Each tab opens from a click and from its address; Back goes to the last one',
    run: async (t) => {
      await home(t);
      await clickTab(t, 'Runs', { settle: 1200 });
      await t.until(() => t.eval(`location.hash === '#runs'`), 'Runs is at #runs');
      await t.find('heading', 'Runs');
      await t.find('combobox', 'Automation');
      await t.find('combobox', 'Status');
      await t.shot('runs-empty', { full: true });
      await clickTab(t, 'Credentials', { settle: 1200 });
      await t.until(() => t.eval(`location.hash === '#credentials'`), 'Credentials is at #credentials');
      await t.find('button', 'Add credential');
      await t.shot('credentials-empty', { full: true });
      await clickTab(t, 'Connections', { settle: 1200 });
      await t.find('button', 'Add server');
      await t.shot('connections-empty', { full: true });
      await t.eval('history.back()');
      await t.find('button', 'Add credential');
      await home(t, '#connections');
      await t.find('heading', 'Connections');
    },
  },
  {
    id: 'sentence', group: 'main', features: ['AUTO-07'],
    title: 'New automation: When offers the four moments, its button closes them; Then offers the goals',
    run: async (t) => {
      await home(t, '#new');
      // the way back: its own ← before, "Automations" in the header's path on the kit
      if (!(await t.has('button', 'Back to Automations'))) await t.find('link', 'Automations');
      await t.click('button', 'When: choose a moment', { settle: 700 });
      for (const m of ['At a time I choose', 'When I press a button', 'When something happens in Newbound', 'When another program calls a web address']) {
        await t.see(m);
      }
      await t.shot('moments');
      await t.find('menu', 'Moments');
      // the list opens inside the card (not a popup): its button closes it.
      // Escape doesn't today; recorded, so the move can't change it unnoticed.
      await t.press('Escape');
      const escCloses = !(await t.has('menu', 'Moments'));
      if (!escCloses) await t.click('button', 'When: choose a moment', { settle: 700 });
      await t.gone('menu', 'Moments', { timeout: 3000 });
      t.ctx.note = 'Escape closes the Moments list: ' + escCloses;
      await t.click('button', 'Then: choose what to do', { settle: 700 });
      await t.see('Build your own');
      await t.shot('goals', { full: true });
    },
  },
  {
    id: 'recipe', group: 'main', features: ['AUTO-08'],
    title: 'A recipe opens as a sentence with blanks',
    run: async (t) => {
      await home(t, '#new');
      await t.click('button', /^Tell me if my website goes down/, { settle: 1200 });
      await t.shot('recipe-website', { full: true });
      t.ctx.note = (await t.eval(`__km.inventory().map(x=>x.role+':'+x.name).slice(8,40).join(' | ')`)).slice(0, 600);
    },
  },
  {
    id: 'signed-out', group: 'main', features: ['AUTO-45'],
    title: 'Without a session, Automations sends you to sign in',
    run: async (t) => {
      await t.open(PAGE, { as: null });
      await t.until(() => t.eval(`/login/.test(location.pathname)`), 'redirect to the sign-in page', 10000);
    },
  },
  {
    id: 'non-admin', group: 'main', features: ['AUTO-45'],
    title: 'A signed-in user who is not an admin',
    run: async (t) => {
      await t.open(PAGE, { as: 'tester', settle: 2000 });
      if (await t.has('button', 'Not now')) await t.click('button', 'Not now');
      t.ctx.note = 'lands on ' + (await t.eval('location.pathname'));
      await t.shot('non-admin', { full: true });
    },
  },

  // ---------------------------------------------------------------- changes
  {
    id: 'list', group: 'list', features: ['AUTO-01', 'AUTO-02', 'AUTO-03', 'AUTO-04', 'AUTO-05', 'AUTO-37', 'AUTO-L03'], timeout: 180,
    title: 'The list: a row with its sentence and switch; On, Run, Duplicate and Delete from ⋮',
    run: async (t) => {
      await home(t);
      const a = await save(t, SAY_HELLO);
      await home(t);
      await t.find('heading', /^(All )?automations$/i);
      await t.find('table', 'Automations');
      for (const c of ['Name', 'Trigger', 'Last run', 'Next run', /^(On|Active)$/]) await t.find('columnheader', c);
      await t.find('row', /^Say hello/);
      const sw = await onSwitch(t, 'Say hello');
      t.expect((await t.state(sw[0], sw[1])).checked, 'a new automation is off');
      await t.shot('one', { full: true });
      // AUTO-02: off at once
      await t.click(sw[0], sw[1], { settle: 1200 });
      await t.until(async () => (await list(t)).some((x) => x.id === a.id && x.enabled === false), 'the switch turns it off');
      // AUTO-03: Run from ⋮, even when off
      await t.click('button', 'More: Say hello', { settle: 600 });
      await t.shot('menu');
      await t.click('menuitem', /^Run( now)?$/, { settle: 1500 });
      // on the kit a command step is listed first (AUT-1 R3's heads-up): Run there
      if (await t.has('dialog', 'Before it runs')) await t.eval(`[...document.querySelectorAll('[role=dialog] .nb-foot button')].find((b)=>b.textContent==='Run').click()`);
      await t.until(async () => ((await runs(t)) || []).length >= 1, 'a run starts', 20000);
      await t.shot('after-run', { full: true });
      // AUTO-04: Duplicate
      await home(t);
      await t.click('button', 'More: Say hello', { settle: 600 });
      await t.click('menuitem', 'Duplicate', { settle: 1500 });
      await t.find('row', /^Say hello \(copy\)/, { timeout: 10000 });
      const copy = (await list(t)).find((x) => x.name === 'Say hello (copy)');
      t.expect(copy && copy.enabled === false, 'the copy is on: ' + JSON.stringify(copy));
      // AUTO-05: Delete asks first
      await t.click('button', 'More: Say hello (copy)', { settle: 600 });
      await t.click('menuitem', /^Delete/, { settle: 800 });
      await t.shot('delete-ask', { full: true });
      t.ctx.note = 'delete asks with: ' + (await t.eval(`__km.inventory().filter(x=>/dialog|textbox|button/.test(x.role)).map(x=>x.role+':'+x.name).slice(-8).join(' | ')`));
    },
  },
  {
    id: 'editor', group: 'editor', features: ['AUTO-13', 'AUTO-18', 'AUTO-19', 'AUTO-L07'], timeout: 180,
    title: 'The editor shows the sentence and the steps; Show details is remembered; leaving with changes asks first',
    run: async (t) => {
      await home(t);
      const a = await save(t, SAY_HELLO);
      await home(t, '#edit/' + a.id);
      await t.see('Device id');
      await t.shot('editor', { full: true });
      const dr = await detailsRole(t);
      await t.click(dr, 'Show details', { settle: 800 });
      await t.shot('editor-details', { full: true });
      await home(t, '#edit/' + a.id);
      t.expect((await t.state(dr, 'Show details')).checked, 'Show details is not remembered');
      // change the name, then leave: Leave without saving?
      const box = await t.eval(`(()=>{const i=__km.all('textbox').find(x=>x.value==='Say hello'); if(!i) return null; i.focus(); i.select(); return __km.name(i);})()`);
      t.expect(box !== null, 'no box holds the name');
      await t.page.type('Say hello again');
      // leave for the list: "Automations" in the header's path on the kit (it has no tabs while editing)
      if (await t.has('tab', 'Runs')) await t.click('tab', 'Runs', { settle: 900 });
      else await t.click('link', 'Automations', { settle: 900 });
      if (await t.has('alertdialog', 'Leave without saving?')) {
        await t.shot('leave-ask');
        await t.click('button', 'Stay', { settle: 600 });
        await t.gone('alertdialog', 'Leave without saving?');
      } else {
        // on the kit: a banner under the header (Alex's answer 6 A)
        await t.see('Say hello again has unsaved changes.');
        await t.find('button', 'Discard changes');
        await t.shot('leave-ask');
        await t.click('button', 'Keep editing', { settle: 600 });
        await t.notSee('has unsaved changes.');
      }
      t.expect(await t.eval(`location.hash.startsWith('#edit/')`), 'Stay left the editor');
      t.ctx.note = 'name box: ' + box;
    },
  },
  {
    id: 'run-detail', group: 'runs', features: ['AUTO-37', 'AUTO-38'], timeout: 180,
    title: 'Runs lists a run; opening it shows each step\'s result',
    run: async (t) => {
      await home(t);
      const a = await save(t, SAY_HELLO);
      // setup: the command the list's Run calls (run_now is an alias, going away)
      const r = await exec(t, 'automations', 'run', { id: a.id, example: null, until: null, watching: false });
      t.expect(r.status === 'ok', 'setup: run: ' + JSON.stringify(r).slice(0, 200));
      await t.until(async () => ((await runs(t)) || []).some((x) => x.status === 'ok'), 'the run finishes', 20000);
      await home(t, '#runs');
      await t.find('row', /Say hello/, { timeout: 10000 });
      await t.shot('runs-one', { full: true });
      await t.click('row', /Say hello/, { settle: 1500 });
      await t.see('Device id');
      await t.shot('run-detail', { full: true });
    },
  },
  {
    id: 'keyboard', group: 'keys', features: ['AUTO-L02'], timeout: 180,
    title: 'Keyboard: ⋮ opens a menu the arrow keys move through and Escape closes; a row opens with Enter',
    run: async (t) => {
      await home(t);
      const a = await save(t, SAY_HELLO);
      await home(t);
      await t.find('row', /^Say hello/);
      await t.click('button', 'More: Say hello', { settle: 600 });
      await t.find('menu', null);
      const f0 = await t.eval(`__km.name(document.activeElement)`);
      await t.press('ArrowDown');
      const f1 = await t.eval(`__km.name(document.activeElement)`);
      t.expect(f0 !== f1, 'ArrowDown did not move in the menu: ' + f0);
      await t.press('Escape');
      t.expect(!(await t.has('menuitem', 'Duplicate')), 'Escape left the menu open');
      // a row (or its name) opens with Enter
      const opened = await t.eval(`(()=>{const r=__km.one('row', /^Say hello/); const f=[r,...r.querySelectorAll('[tabindex],a,button')].find(e=>e.tabIndex>=0 && !/More/.test(__km.name(e))); if(!f) return null; f.focus(); return __km.role(f)+':'+__km.name(f);})()`);
      t.expect(opened, 'nothing in the row takes focus');
      await t.press('Enter');
      await t.until(() => t.eval(`location.hash.startsWith('#edit/')`), 'Enter on the row opens the editor (focused ' + opened + ')', 8000);
      t.ctx.note = 'menu focus ' + f0 + ' → ' + f1 + '; row focus ' + opened;
    },
  },
  {
    id: 'credential', group: 'vault', features: ['AUTO-42'], timeout: 180,
    title: 'Add credential saves a secret; the value is never shown again',
    run: async (t) => {
      await home(t, '#credentials');
      await t.click('button', 'Add credential', { settle: 900 });
      await t.shot('add-credential', { full: true });
      t.ctx.note = (await t.eval(`__km.inventory().filter(x=>/textbox|combobox|button|dialog/.test(x.role)).map(x=>x.role+':'+x.name).join(' | ')`)).slice(0, 600);
      await t.click('button', 'Cancel', { settle: 600 });
      await t.gone('dialog', 'Add credential');
      const r = await exec(t, 'vault', 'set', { name: 'kmsecret', kind: 'token', value: 'kitmove-secret-value', note: 'made by the kit-move suite' });
      t.expect(r.status === 'ok', 'setup: vault.set: ' + JSON.stringify(r).slice(0, 200));
      await t.open(PAGE + '?reload#credentials', { settle: 2000 });
      await t.see('kmsecret');
      t.expect(!(await t.eval(`document.body.innerText.includes('kitmove-secret-value')`)), 'the value is on the page');
      await t.shot('credentials-one', { full: true });
    },
  },

  // ---------------------------------------------------------------- the move (kit only)
  // These check what the move brings: they fail before it, by design.
  {
    id: 'heads-up', group: 'headsup', features: ['AUTO-53'], timeout: 180,
    title: 'Run asks first when a step does something real; Cancel sends nothing; "Don\u2019t ask again" holds until that step changes',
    run: async (t) => {
      await home(t);
      const a = await save(t, { name: 'Write a file', description: 'd', steps: [
        { id: 's1', name: 'Look it up', kind: 'http', params: { method: 'GET', url: 'http://127.0.0.1:9/', headers: {}, query: {} } },
        { id: 's2', name: 'Write it', kind: 'script', params: { shell: '', script: 'echo hi', cwd: '', env: {} } }] });
      await fresh(t, '#edit/' + a.id);
      await t.click('button', 'Run', { settle: 900 });
      await t.find('dialog', 'Before it runs');
      await t.see('This step does something real:');
      await t.see('Runs a script on this machine');
      t.expect(!(await t.eval(`document.querySelector('[role=dialog]').innerText.includes('Look it up')`)), 'a GET step is listed');
      await t.shot('heads-up', { full: true });
      await t.click('button', 'Cancel', { settle: 600 });
      await t.gone('dialog', 'Before it runs');
      t.expect(!((await runs(t)) || []).length, 'Cancel started a run');
      // Escape closes it too, and sends nothing
      await t.click('button', 'Run', { settle: 900 });
      await t.find('dialog', 'Before it runs');
      await t.press('Escape');
      await t.gone('dialog', 'Before it runs');
      t.expect(!((await runs(t)) || []).length, 'Escape started a run');
      // Don't ask again, then Run
      await t.click('button', 'Run', { settle: 900 });
      await t.click('checkbox', 'Don\u2019t ask again for this automation', { settle: 300 });
      await t.eval(`[...document.querySelectorAll('[role=dialog] .nb-foot button')].find((b)=>b.textContent==='Run').click()`);
      await t.until(async () => ((await runs(t)) || []).length === 1, 'Run in the heads-up starts one run', 15000);
      await t.find('dialog', /Write a file/);   // the run opens in its drawer
      // the next Run doesn't ask
      await fresh(t, '#edit/' + a.id);
      await t.click('button', 'Run', { settle: 1500 });
      t.expect(!(await t.has('dialog', 'Before it runs')), 'it asked again with nothing changed');
      await t.until(async () => ((await runs(t)) || []).length === 2, 'the second Run starts at once', 15000);
      // a listed step that changes asks again, marked "changed"
      await save(t, { id: a.id, name: 'Write a file', description: 'd', steps: [
        { id: 's1', name: 'Look it up', kind: 'http', params: { method: 'GET', url: 'http://127.0.0.1:9/', headers: {}, query: {} } },
        { id: 's2', name: 'Write it', kind: 'script', params: { shell: '', script: 'echo changed', cwd: '', env: {} } }] });
      await fresh(t, '#edit/' + a.id);
      await t.click('button', 'Run', { settle: 900 });
      await t.find('dialog', 'Before it runs');
      await t.see('Step 2 changed since you checked \u201cDon\u2019t ask again\u201d.');
      await t.see('changed');
      await t.shot('heads-up-changed', { full: true });
    },
  },
  {
    id: 'example-drawer', group: 'example', features: ['AUTO-03', 'AUTO-32', 'AUTO-54'], timeout: 180,
    title: 'Run\u2026 on a webhook automation: the example as fields or JSON, the real steps listed, then a run marked "example"',
    run: async (t) => {
      await home(t);
      await save(t, { name: 'Release notes', description: 'd', trigger: { kind: 'webhook' }, steps: [
        { id: 's1', name: 'Post it', kind: 'http', params: { method: 'POST', url: 'http://127.0.0.1:9/', headers: {}, query: {} } }] });
      await fresh(t);
      await t.click('button', 'More: Release notes', { settle: 600 });
      await t.click('menuitem', 'Run\u2026', { settle: 1500 });
      await t.find('dialog', 'Run with an example');
      await t.see('Then, for real');
      await t.see('Sends POST to 127.0.0.1:9');
      await t.click('radio', 'JSON', { settle: 400 });
      await t.fill('textbox', 'Example message as JSON', '{"method":"POST","body":{"title":"Release 2.4.1"},"query":{},"headers":{}}');
      await t.click('radio', 'Fields', { settle: 400 });
      t.expect(await t.eval(`__km.one('textbox','title').value`) === 'Release 2.4.1', 'the field doesn\u2019t show the JSON\u2019s value');
      await t.shot('example-drawer', { full: true });
      await t.eval(`[...document.querySelectorAll('[role=dialog] .nb-foot button')].find((b)=>b.textContent==='Run').click()`);
      const r = await t.until(async () => ((await runs(t)) || [])[0], 'a run starts', 15000);
      t.expect(r.label === 'run · example', 'the run is labeled ' + r.label);
      await t.see('Release notes started.');
    },
  },
  {
    id: 'page-search', group: 'search', features: ['AUTO-55'], timeout: 180,
    title: 'Search automations: / goes to it, it filters by name, and says when nothing matches',
    run: async (t) => {
      await home(t);
      await save(t, SAY_HELLO);
      await save(t, { ...SAY_HELLO, name: 'Daily backup' });
      await fresh(t);
      await t.find('row', /^Daily backup/);
      await t.press('/');
      t.expect(await t.eval(`__km.name(document.activeElement)`) === 'Search automations', '/ didn\u2019t go to the search');
      await t.page.type('back');
      await t.until(async () => !(await t.has('row', /^Say hello/)), 'the search hides what doesn\u2019t match', 3000);
      await t.find('row', /^Daily backup/);
      await t.page.type('zz');
      await t.see('No automations match \u201cbackzz\u201d.');
      await t.shot('search-none', { full: true });
      await t.click('button', 'Clear search', { settle: 600 });
      await t.find('row', /^Say hello/);
      // the address fills it in (#q=, for Newbound search's "Search in\u2026")
      await fresh(t, '#q=hello');
      await t.find('row', /^Say hello/);
      t.expect(!(await t.has('row', /^Daily backup/)), '#q= didn\u2019t filter');
    },
  },
  {
    id: 'delete-inline', group: 'remove', features: ['AUTO-05'], timeout: 180,
    title: 'Delete automation\u2026 opens a type-the-name confirm under the row; Escape puts it away; the name deletes it',
    run: async (t) => {
      await home(t);
      await save(t, SAY_HELLO);
      await fresh(t);
      await t.click('button', 'More: Say hello', { settle: 600 });
      await t.click('menuitem', 'Delete automation\u2026', { settle: 800 });
      await t.see('Type \u201cSay hello\u201d to delete it.');
      t.expect((await t.state('button', 'Delete automation')).disabled, 'Delete works before the name is typed');
      await t.shot('delete-inline', { full: true });
      await t.click('textbox', 'Type \u201cSay hello\u201d to delete it.');   // a picture takes the focus away
      await t.press('Escape');
      await t.notSee('Type \u201cSay hello\u201d to delete it.');
      t.expect((await list(t)).length === 1, 'Escape deleted it');
      await t.click('button', 'More: Say hello', { settle: 600 });
      await t.click('menuitem', 'Delete automation\u2026', { settle: 800 });
      await t.page.type('Say hello');
      await t.press('Enter');
      await t.until(async () => (await list(t)).length === 0, 'the name deletes it', 10000);
      await t.see('Say hello deleted.');
    },
  },

  // ---------------------------------------------------------------- states
  {
    id: 'states', group: 'main', features: [],
    title: 'Pictures of every state: loading, failed, phone width',
    run: async (t) => {
      await t.intercept([{ cmd: 'automations.list', action: 'hang' }]);
      await t.open(PAGE, { settle: 1500 });
      await t.shot('loading');
      await t.intercept([{ cmd: 'automations.list', action: 'fail', msg: 'Simulated failure' }]);
      await t.open(PAGE, { settle: 1500 });
      await t.shot('failed');
      t.ctx.note = 'dialogs: ' + JSON.stringify(t.dialogs()) + '; on screen: ' + (await t.eval(`__km.inventory().filter(x=>/alert|status/.test(x.role)).map(x=>x.role+':'+x.name).join(' | ')`));
      await t.intercept([]);
      await t.viewport(390, 844, true);
      await home(t);
      await t.shot('phone', { full: true });
      await home(t, '#runs');
      await t.shot('phone-runs', { full: true });
    },
  },

  {
    id: 'save-busy', group: 'busy', features: [],
    title: 'While Save works, the header says "Saving…" with a ring, and a second press does nothing (the kit\'s setBusy)',
    run: async (t) => {
      await home(t);
      const a = await save(t, SAY_HELLO);
      await home(t, '#edit/' + a.id);
      await t.see('Device id');
      const box = await t.eval(`(()=>{const i=__km.all('textbox').find(x=>x.value==='Say hello'); if(!i) return null; i.focus(); i.select(); return __km.name(i);})()`);
      t.expect(box !== null, 'no box holds the name');
      await t.page.type('Say hello again');
      await t.intercept([{ cmd: 'automations.save', action: 'hang' }]);
      await t.click('button', 'Save', { settle: 600 });
      const busy = `(()=>{const b=document.querySelector('.nb-hdr-action'); return b && b.getAttribute('aria-busy')==='true' && /Saving…/.test(b.getAttribute('aria-label')||b.textContent) ? 'busy' : null;})()`;
      await t.until(async () => t.eval(busy), 'the page action says Saving…', 5000);
      await t.shot('save-busy');
      await t.click('button', 'Saving…', { settle: 600, force: true });
      t.expect(await t.eval(busy), 'a second press ended "Saving…"');
      await t.intercept([]);
    },
  },

  // ---------------------------------------------------------------- Alex's picks (Dec 29)
  {
    id: 'details-names', group: 'names', features: ['AUTO-19'], timeout: 180,
    title: 'With Show details on, technical names are only in the ⓘ buttons, never inline next to the words',
    run: async (t) => {
      await home(t);
      const a = await save(t, NIGHTLY);
      const r = await exec(t, 'automations', 'run', { id: a.id, example: null, until: null, watching: false });
      t.expect(r.status === 'ok', 'setup: run: ' + JSON.stringify(r).slice(0, 200));
      await t.until(async () => ((await runs(t)) || []).some((x) => x.status !== 'running'), 'the run finishes', 20000);
      await fresh(t, '#edit/' + a.id);
      const dr = await detailsRole(t);
      if (!(await t.state(dr, 'Show details')).checked) await t.click(dr, 'Show details', { settle: 800 });
      const bad = [], TIMES = [];
      for (const hash of ['#edit/' + a.id, '', '#runs', '#runs/' + r.data.id, '#connections']) {
        const t0 = Date.now();
        await fresh(t, hash);
        const t1 = Date.now();
        await t.sleep(800);
        const found = await t.eval(inlineNames(a.id));
        TIMES.push((hash || '#') + ' open ' + (t1 - t0) + ' scan ' + (Date.now() - t1 - 800));
        t.ctx.note = TIMES.join('; ');
        if (found.length) bad.push((hash || '#') + ': ' + found.join(', '));
        if (hash === '#edit/' + a.id) {
          await t.shot('names-editor', { full: true });
          // the automation's ID is in its ⓘ, with Copy
          const n = await t.eval(`[...document.querySelectorAll('button.nb-info')].filter(b=>b.getAttribute('aria-label')==='About Nightly check' && b.getClientRects().length).length`);
          if (n < 1) bad.push('the editor: no ⓘ for the automation');
          else {
            await t.eval(`[...document.querySelectorAll('button.nb-info')].find(b=>b.getAttribute('aria-label')==='About Nightly check' && b.getClientRects().length).click()`);
            const pop = await t.until(async () => t.eval(`(()=>{const p=document.querySelector('.nb-info-pop'); return p && p.getClientRects().length ? p.innerText : null;})()`), 'the ⓘ opens', 5000);
            if (pop.indexOf(a.id) === -1) bad.push('the automation\'s ⓘ doesn\'t hold its ID: ' + pop.slice(0, 200));
            await t.shot('names-info');
            await t.press('Escape');
          }
        }
      }
      t.expect(!bad.length, 'technical names shown inline with Show details on: ' + bad.join(' | '));
    },
  },
  {
    id: 'us-dates', group: 'dates', features: ['AUTO-12', 'AUTO-37'], timeout: 180,
    title: 'Dates read in US order, "Wed, Dec 30, 02:00": the next runs, the runs, a run and their hover times; never the day before the month',
    run: async (t) => {
      await home(t);
      const a = await save(t, NIGHTLY);
      const r = await exec(t, 'automations', 'run', { id: a.id, example: null, until: null, watching: false });
      t.expect(r.status === 'ok', 'setup: run: ' + JSON.stringify(r).slice(0, 200));
      await t.until(async () => ((await runs(t)) || []).some((x) => x.status !== 'running'), 'the run finishes', 20000);
      await fresh(t, '#edit/' + a.id);
      const line = await t.until(async () => t.eval(`(()=>{const m=document.body.innerText.match(/\\b(Mon|Tue|Wed|Thu|Fri|Sat|Sun),? ?[^\\n]{0,14}\\d\\d:\\d\\d/); return m ? m[0] : null;})()`), 'the next runs show', 10000);
      t.ctx.note = 'next runs: ' + line;
      t.expect(new RegExp('^(Mon|Tue|Wed|Thu|Fri|Sat|Sun), ' + MON + ' \\d{1,2}, \\d\\d:\\d\\d$').test(line), 'the next runs read "' + line + '", not "Wed, Dec 30, 02:00"');
      await t.shot('dates-editor');
      const bad = [], TIMES = [];
      for (const hash of ['#edit/' + a.id, '', '#runs', '#runs/' + r.data.id]) {
        await fresh(t, hash);
        await t.sleep(800);
        const found = await t.eval(`(()=>{const re=new RegExp('\\\\b\\\\d{1,2} ${MON}\\\\b','g'); const txt=[document.body.innerText].concat([...document.querySelectorAll('[title]')].map(e=>e.getAttribute('title'))).join('\\n'); return [...new Set(txt.match(re)||[])];})()`);
        if (found.length) bad.push((hash || '#') + ': ' + found.join(', '));
      }
      t.expect(!bad.length, 'day before month: ' + bad.join(' | '));
      await t.shot('dates-run');
    },
  },

  // ---------------------------------------------------------------- an older Newbound
  // The moved page on a device whose Newbound is older than the kit (kit v1
  // "Older peers"): it must say so clearly, never stay empty or bare. Faked in
  // the page: app.ui's version is hidden (an app.ui before ui.version), or
  // app.ui never calls uiReady (older still). Before the move the page doesn't
  // need the kit, so it simply works. (On a real core bc0ee1ad, checked by
  // hand, the moved page shows the same message.)
  {
    id: 'old-newbound', group: 'main', features: [],
    title: 'On an older Newbound (no ui.version), Automations says it needs a newer one, with Peers and All apps',
    run: async (t) => {
      await t.beforeLoad(`(()=>{Object.defineProperty(HTMLBodyElement.prototype,'ui',{configurable:true,get(){return this.__kmui},set(v){Object.defineProperty(v,'version',{configurable:true,get(){return undefined},set(){}});this.__kmui=v;}});})()`);
      await t.open(PAGE, { settle: 2500 });
      const st = await t.until(async () => (await t.eval(`/needs a newer Newbound/.test(document.body.innerText)`)) ? 'message'
        : ((await t.has('tab', 'Automations')) || (await t.has('button', 'All')) || (await t.has('button', 'Not now')) ? 'works' : null), 'the page draws', 15000);
      t.ctx.note = st === 'message' ? 'says it needs a newer Newbound' : 'works (not on the kit)';
      if (st === 'message') {
        await t.find('heading', 'Automations'); await t.find('link', 'Open Peers'); await t.find('link', 'All apps');
        if (await t.eval(`!!document.querySelector('.au-page') && getComputedStyle(document.querySelector('.au-page')).display !== 'none'`)) throw new Error('the page shows through under the message');
      }
      await t.shot('old-newbound');
    },
  },
  {
    id: 'no-ui-ready', group: 'main', features: [],
    title: 'If app.ui never calls uiReady, Automations says it needs a newer Newbound within 10 seconds, never an empty page',
    run: async (t) => {
      await t.beforeLoad(`(()=>{Object.defineProperty(HTMLBodyElement.prototype,'ui',{configurable:true,get(){return this.__kmui},set(v){Object.defineProperty(v,'ready',{configurable:true,get(){return function(){}},set(){}});this.__kmui=v;}});})()`);
      await t.open(PAGE, { settle: 1500 });
      const st = await t.until(async () => (await t.eval(`/needs a newer Newbound/.test(document.body.innerText)`)) ? 'message'
        : ((await t.has('tab', 'Automations')) || (await t.has('button', 'Not now')) ? 'works' : null), 'something on the page', 12000);
      t.ctx.note = st;
      if (st === 'message') { await t.find('link', 'Open Peers'); await t.find('link', 'All apps'); }
      await t.shot('no-ui-ready');
    },
  },

  // ---------------------------------------------------------------- the nine
  {
    id: 'trigger-problem', group: 'slots', features: ['AUTO-06'], timeout: 180,
    title: 'A trigger Automations can\'t use: the row says why, in red, under the name',
    run: async (t) => {
      await home(t);
      // 16 different app events fill every listener slot; the 17th can't be watched
      for (let n = 1; n <= 17; n++) {
        await save(t, { name: 'Watch ' + n, description: 'd', trigger: { kind: 'event', app: 'km_app', event: 'ev' + n }, steps: SAY_HELLO.steps });
      }
      await fresh(t);
      await t.find('row', /^Watch 17/, { timeout: 10000 });
      const why = 'At most 16 different app events can be watched at once; not watching km_app/ev17.';
      await t.see(why);
      const where = await t.eval(`(()=>{
        const rows = __km.all('row').filter((r) => r.textContent.includes(${JSON.stringify(why)}));
        const r = rows[0]; if (!r) return null;
        const name = [...r.querySelectorAll('*')].reverse().find((e) => e.textContent.trim() === 'Watch 17');
        const msg = [...r.querySelectorAll('*')].reverse().find((e) => e.textContent.trim() === ${JSON.stringify(why)});
        return { rows: rows.map((x) => __km.name(x).slice(0, 20)), below: !!(name && msg && msg.getBoundingClientRect().top >= name.getBoundingClientRect().bottom - 2) };
      })()`);
      t.expect(where && where.rows.length === 1 && /^Watch 17/.test(where.rows[0]), 'the reason is on the 17th row only: ' + JSON.stringify(where));
      t.expect(where.below, 'the reason is not under the name');
      const red = await look(t, `const r=__km.all('row').find((x)=>/^Watch 17/.test(__km.name(x))); return holder(r, ${JSON.stringify(why)});`);
      t.expect(red && red.red, 'the reason is not red: ' + JSON.stringify(red));
      await t.shot('trigger-problem', { full: true });
      t.ctx.note = 'reason color ' + JSON.stringify(red);
    },
  },
  {
    id: 'backup-recipe', group: 'recipes', features: ['AUTO-08', 'AUTO-09'], timeout: 240,
    title: 'The backup recipe with "post to a chat if it fails" saves the backup and a second automation that posts the failure',
    run: async (t) => {
      await fresh(t, '#new');
      await t.click('button', /^Back up a folder every night/, { settle: 1500 });
      t.expect(await saveWaits(t), 'Save works before the blanks are filled');
      // folder: / then tmp; where: /
      await t.click('option', 'This computer (/)', { settle: 1200 });
      await t.click('option', 'tmp', { settle: 1200 });
      await t.click('button', 'Use this folder', { settle: 1200 });
      await t.find('button', 'tmp');
      await t.click('option', 'This computer (/)', { settle: 1200 });
      await t.click('button', 'Use this folder', { settle: 1200 });
      // what if it fails
      await t.click('menuitem', /^Post to a chat if it fails/, { settle: 1000 });
      await t.fill('textbox', 'The chat’s webhook address', 'http://127.0.0.1:9/kitmove-hook');
      await t.click('button', 'Use it', { settle: 1000 });
      await t.until(async () => saveReady(t), 'Save works once every blank is filled', 8000);
      await t.shot('backup-filled', { full: true });
      await t.click('button', 'Save', { settle: 1500 });
      const all = await t.until(async () => { const l = await list(t); return l.length === 2 ? l : null; }, 'two automations are saved', 15000);
      const backup = all.find((a) => a.name === 'Back up tmp');
      const tell = all.find((a) => a.name === 'Back up tmp: tell me it failed');
      t.expect(backup && tell, 'names: ' + all.map((a) => a.name).join(', '));
      const rec = (await exec(t, 'automations', 'get', { id: backup.id })).data;
      const second = (await exec(t, 'automations', 'get', { id: tell.id })).data;
      t.expect(rec.on_failure === tell.id, 'the backup\'s on_failure is not the second automation: ' + rec.on_failure);
      t.expect(rec.trigger.kind === 'schedule' && rec.steps[0].params.cmd === 'zip', 'the backup: ' + JSON.stringify(rec).slice(0, 300));
      const post = second.steps[0];
      t.expect(post.kind === 'http' && post.params.url === 'http://127.0.0.1:9/kitmove-hook' && /\{\{trigger\.data\.error\}\}/.test(post.params.json.text),
        'the second posts the failure to the chat: ' + JSON.stringify(post).slice(0, 300));
      await fresh(t);
      await t.find('row', /^Back up tmp: tell me it failed/);
      await t.shot('backup-two', { full: true });
    },
  },
  {
    id: 'machine-offline', group: 'main', features: ['AUTO-11'],
    title: 'With no other machine, the offline recipe says so and can\'t be saved',
    run: async (t) => {
      await fresh(t, '#new');
      await t.click('button', /^Tell me when a machine goes offline/, { settle: 1500 });
      if (!(await t.has('menu', 'which machine'))) await t.click('button', 'which machine', { settle: 800 });
      await t.see('No other machines yet. Connect one in the Peers app first.');
      await t.shot('offline-no-machines', { full: true });
      t.expect(await saveWaits(t), 'Save works with no machine to check');
      // the other blank filled, it still can't be saved
      await t.click('button', 'which chat', { settle: 800 });
      await t.fill('textbox', 'The chat’s webhook address', 'http://127.0.0.1:9/kitmove-hook');
      await t.click('button', 'Use it', { settle: 1000 });
      t.expect(await saveWaits(t), 'Save works once the chat is filled, with no machine');
      await t.click('button', 'Save', { settle: 1000, force: true });
      await t.shot('offline-save-pressed', { full: true });
      t.expect((await list(t)).length === 0, 'something was saved');
    },
  },
  {
    id: 'views', group: 'views', features: ['AUTO-12'], timeout: 180,
    title: 'Open the full editor and Simple view switch views; each automation keeps its own, in this browser',
    run: async (t) => {
      await home(t);
      const a = await save(t, { ...SAY_HELLO, name: 'View A' });
      const b = await save(t, { ...SAY_HELLO, name: 'View B' });
      const view = async (tt) => (await tt.has('button', 'Simple view')) ? 'full' : (await tt.has('button', 'Open the full editor')) ? 'simple' : 'none';
      await fresh(t, '#edit/' + a.id);
      await t.see('Device id');
      t.expect(await view(t) === 'full', 'a saved automation opens in ' + await view(t));
      await t.click('button', 'Simple view', { settle: 1000 });
      t.expect(await view(t) === 'simple', 'Simple view shows ' + await view(t));
      await t.shot('simple', { full: true });
      await fresh(t, '#edit/' + a.id);
      await t.see('Device id');
      t.expect(await view(t) === 'simple', 'A after a reload: ' + await view(t));
      await fresh(t, '#edit/' + b.id);
      await t.see('Device id');
      t.expect(await view(t) === 'full', 'B took A\'s view: ' + await view(t));
      // another browser profile doesn't have A's choice
      const p2 = await t.profile();
      await p2.open(PAGE + '#edit/' + a.id, { settle: 2000 });
      if (await p2.has('button', 'Not now')) await p2.click('button', 'Not now');
      await p2.see('Device id');
      t.expect(await view(p2) === 'full', 'another browser has A\'s view: ' + await view(p2));
      // and back
      await fresh(t, '#edit/' + a.id);
      await t.click('button', 'Open the full editor', { settle: 1000 });
      t.expect(await view(t) === 'full', 'Open the full editor shows ' + await view(t));
      await fresh(t, '#edit/' + a.id);
      await t.see('Device id');
      t.expect(await view(t) === 'full', 'A after a reload: ' + await view(t));
    },
  },
  {
    id: 'add-step', group: 'main', features: ['AUTO-14'], timeout: 240,
    title: 'Add step: goals by group, Build your own, and gray steps that say why',
    run: async (t) => {
      await fresh(t, '#new/full');
      const steps = () => t.eval(`__km.all('textbox').filter((x)=>/^Step \\d+ name$/.test(__km.name(x))).length`);
      await t.click('button', 'Add step', { settle: 800 });
      await t.find('menu', 'Add step');
      for (const g of ['Tell someone', 'Files', 'My machines', 'The web', 'Decide', 'Build your own:']) await t.see(g);
      for (const k of ['Command', 'Script', 'HTTP request', 'MCP tool']) await t.find('menuitem', k);
      await t.shot('add-step', { full: true });
      // with no connections and no MCP servers, two are gray and say why
      const app = await t.state('menuitem', /^Use a connected app/);
      t.expect(app.disabled, 'Use a connected app works with no connections');
      await t.find('menuitem', /^Use a connected app No connected apps yet\. Add one on the Connections tab\./);
      const mcp = await t.state('menuitem', 'MCP tool');
      t.expect(mcp.disabled, 'MCP tool works with no servers');
      const mcpWhy = await t.eval(`(()=>{const e=__km.one('menuitem','MCP tool'); return e.title || e.getAttribute('aria-description') || '';})()`);
      t.expect(/No MCP servers yet/.test(mcpWhy), 'MCP tool doesn\'t say why: ' + mcpWhy);
      const on = await look(t, `return holder(__km.one('menuitem', /^Post to a chat/), 'Post to a chat');`);
      const off = await look(t, `return holder(__km.one('menuitem', /^Use a connected app/), 'Use a connected app');`);
      const onOwn = await look(t, `return holder(__km.one('menuitem', 'Script'), 'Script');`);
      const offOwn = await look(t, `return holder(__km.one('menuitem', 'MCP tool'), 'MCP tool');`);
      t.expect(off.contrast < on.contrast - 1, 'Use a connected app is not gray: ' + JSON.stringify({ on, off }));
      t.expect(offOwn.contrast < onOwn.contrast - 1, 'MCP tool is not gray: ' + JSON.stringify({ onOwn, offOwn }));
      // a gray one adds nothing
      const n0 = await steps();
      await t.click('menuitem', /^Use a connected app/, { settle: 600 });
      t.expect(await steps() === n0, 'a gray goal added a step');
      if (await t.has('menu', 'Add step')) await t.press('Escape');
      // each goal and each kind that works adds its step
      const added = [];
      for (const g of [/^Post to a chat/, /^Zip a folder/, /^List a folder/, /^Check disk space/, /^Is a machine online\?/, /^Run a script/,
        /^Check a website/, /^Call a web address/, /^Only continue if/, 'Command', 'Script', 'HTTP request']) {
        const before = await steps();
        await t.click('button', 'Add step', { settle: 700 });
        await t.click('menuitem', g, { settle: 700 });
        t.expect(await steps() === before + 1, 'no step added for ' + g);
        added.push(String(g));
      }
      t.ctx.note = 'added ' + added.length + ' steps; gray contrast ' + off.contrast.toFixed(1) + ' vs ' + on.contrast.toFixed(1) + ', MCP ' + offOwn.contrast.toFixed(1) + ' vs ' + onOwn.contrast.toFixed(1);
    },
  },
  {
    id: 'picker', group: 'picker', features: ['AUTO-16'], timeout: 240,
    title: 'The { } picker lists trigger data, an earlier step\'s output, the run and credentials, with the last value of each',
    run: async (t) => {
      await home(t);
      const v = await exec(t, 'vault', 'set', { name: 'kmsecret', kind: 'token', value: 'kitmove-secret-value', note: 'made by the kit-move suite' });
      t.expect(v.status === 'ok', 'setup: vault.set: ' + JSON.stringify(v).slice(0, 200));
      const a = await save(t, { name: 'Pick a field', description: 'd', trigger: { kind: 'event', app: 'km_app', event: 'ping' }, steps: [
        { id: 's1', name: 'Say hi', kind: 'script', params: { shell: '', script: 'echo hi', cwd: '', env: {} } },
        { id: 's2', name: 'Post it', kind: 'http', params: { method: 'POST', url: 'http://127.0.0.1:9/', headers: {}, query: {} } }] });
      const r = await exec(t, 'automations', 'run', { id: a.id, example: { who: 'me' }, until: 's1', watching: false });
      t.expect(r.status === 'ok', 'setup: run: ' + JSON.stringify(r).slice(0, 200));
      await t.until(async () => ((await runs(t)) || []).some((x) => x.status !== 'running' && x.status !== 'queued'), 'the run ends', 20000);
      await fresh(t, '#edit/' + a.id);
      await t.see('Post it');
      if (!(await t.has('textbox', 'Request'))) await t.click('button', 'Expand step 2', { settle: 900 });
      await t.fill('textbox', 'Request', '');
      // the { } button of the Request field
      const pt = await t.eval(`(()=>{const i=__km.one('textbox','Request'); let w=i.parentElement; while(w && !w.querySelector('button')) w=w.parentElement; const b=[...w.querySelectorAll('button')].find((x)=>__km.name(x)==='Insert a field'); return b ? __km.point(b) : null;})()`);
      t.expect(pt, 'the Request field has no Insert a field button');
      await t.page.mouse(pt.x, pt.y);
      await t.page.idle(800);
      await t.find('dialog', 'Insert a field');
      const opts = await t.eval(`__km.all('option').map((o)=>__km.name(o))`);
      const groups = await t.eval(`(()=>{const d=__km.one('dialog','Insert a field'); return [...d.querySelectorAll('[role=presentation]')].map((g)=>g.textContent.trim());})()`);
      t.ctx.note = 'groups: ' + groups.join(' | ') + '\noptions: ' + opts.join(' | ');
      const has = (re, what) => t.expect(opts.some((o) => re.test(o)), what + ' is not in the picker');
      t.expect(groups[0] === 'Trigger', 'the first group is ' + groups[0]);
      t.expect(groups.some((g) => /^1 · Say hi — last run/.test(g)), 'no group for step 1 with its last run');
      t.expect(groups.includes('Run') && groups.includes('Credentials'), 'groups: ' + groups.join(', '));
      // a person sees names, not paths (Show details adds the paths)
      has(/^who "me"$/, 'the trigger\'s who with its last value "me"');
      has(/^Output text "hi\\n"$/, 'step 1\'s output with its last value');
      has(/^Worked yes$/, 'step 1\'s ok with its last value');
      has(/^This run’s id/, 'the run\'s id');
      has(/^Credential kmsecret/, 'the credential');
      const s2 = await t.eval(`(()=>{const d=__km.one('dialog','Insert a field'); return [...d.querySelectorAll('[data-path]')].map((r)=>r.dataset.path).filter((p)=>/^steps\\.s2\\./.test(p));})()`);
      t.expect(!s2.length, 'step 2 offers its own output: ' + s2.join(', '));
      t.expect(!(await t.eval(`document.body.innerText.includes('kitmove-secret-value')`)), 'the credential\'s value is on the page');
      // the picture shows the stdout fields only: the others hold timings that differ every run
      await t.fill('combobox', 'Search fields', 'stdout');
      await t.find('option', /^Output text "hi\\n"$/);
      t.expect(!(await t.has('option', /^Took /)), 'the search shows fields it doesn\'t match');
      await t.shot('picker', { full: true });
      // picking one inserts its reference
      await t.click('option', /^Output text /, { settle: 800 });
      await t.gone('dialog', 'Insert a field');
      const val = await t.eval(`__km.one('textbox','Request').value`);
      t.expect(val === '{{steps.s1.output.stdout}}', 'the Request field holds ' + val);
      await t.find('button', /\. Change it$/);
      await t.shot('picked', { full: true });
    },
  },
  {
    id: 'used-by', group: 'usedby', features: ['AUTO-L04'], timeout: 180,
    title: 'A credential\'s Used by opens its list on hover and on keyboard focus; Escape closes it',
    run: async (t) => {
      await home(t);
      const v = await exec(t, 'vault', 'set', { name: 'kmsecret', kind: 'token', value: 'kitmove-secret-value', note: 'made by the kit-move suite' });
      t.expect(v.status === 'ok', 'setup: vault.set: ' + JSON.stringify(v).slice(0, 200));
      await save(t, { name: 'Uses the secret', description: 'd', steps: [
        { id: 's1', name: 'Call it', kind: 'http', params: { method: 'GET', url: 'http://127.0.0.1:9/', headers: { Authorization: 'Bearer {{secret:kmsecret}}' }, query: {} } }] });
      await fresh(t, '#credentials');
      await t.see('kmsecret');
      await t.see('1 automation');
      const chip = `[...document.querySelectorAll('*')].reverse().find((e)=>e.textContent.trim()==='1 automation')`;
      const tip = () => t.has('tooltip', /Used by/);
      t.expect(!(await tip()), 'the list is open before anything');
      // hover
      const p = await t.eval(`__km.point(${chip})`);
      await t.page.hover(p.x, p.y);
      await t.until(tip, 'hovering opens the list', 3000);
      await t.see('Uses the secret');
      await t.see('step s1');
      await t.shot('used-by-hover', { full: true });
      await t.page.hover(5, 5);
      await t.until(async () => !(await tip()), 'moving away closes the list', 3000);
      // keyboard: Tab onto it from the control before it
      const prev = await t.eval(`(()=>{const c=${chip}; const all=[...document.querySelectorAll('a[href],button,input,select,textarea,[tabindex]')].filter((e)=>e.tabIndex>=0 && e.offsetParent); const i=all.indexOf(c); if(i<1) return null; all[i-1].focus(); return __km.name(all[i-1]);})()`);
      t.expect(prev !== null, 'Used by takes no keyboard focus');
      await t.press('Tab');
      t.expect(await t.eval(`document.activeElement === ${chip}`), 'Tab did not reach Used by (from ' + prev + ')');
      await t.until(tip, 'focus opens the list', 3000);
      await t.press('Escape');
      await t.until(async () => !(await tip()), 'Escape closes the list', 3000);
      t.ctx.note = 'Tab from ' + prev;
    },
  },
  {
    id: 'code-box', group: 'main', features: ['AUTO-L05'], timeout: 180,
    title: 'A script box: Tab types two spaces and stays; the box grows with its text, up to 20 lines',
    run: async (t) => {
      await fresh(t, '#new/full');
      await t.click('button', 'Add step', { settle: 800 });
      await t.click('menuitem', 'Script', { settle: 900 });
      await t.find('textbox', 'Script');
      const box = `__km.one('textbox','Script')`;
      const size = () => t.eval(`(()=>{const b=${box}; return {h: b.getBoundingClientRect().height, rows: b.rows, sh: b.scrollHeight, ch: b.clientHeight, v: b.value, at: b.selectionStart, focused: document.activeElement===b};})()`);
      await t.click('textbox', 'Script');
      const s0 = await size();
      await t.page.type('one\ntwo\nthree\nfour\nfive\nsix');
      await t.page.idle(300);
      const s1 = await size();
      t.expect(s1.h > s0.h + 20, 'the box did not grow: ' + s0.h + ' → ' + s1.h);
      t.expect(s1.sh <= s1.ch + 2, 'six lines don\'t fit the box');
      // Tab: two spaces at the caret, focus stays
      await t.eval(`(()=>{const b=${box}; b.setSelectionRange(3,3);})()`);
      await t.press('Tab');
      const s2 = await size();
      t.expect(s2.focused, 'Tab left the box');
      t.expect(s2.v.startsWith('one  \ntwo'), 'Tab typed ' + JSON.stringify(s2.v.slice(0, 12)));
      t.expect(s2.at === 5, 'the caret is at ' + s2.at);
      // up to 20 lines, then it scrolls
      await t.eval(`(()=>{const b=${box}; b.setSelectionRange(b.value.length,b.value.length);})()`);
      await t.page.type(Array.from({ length: 24 }, (_, i) => '\nline ' + i).join(''));
      await t.page.idle(300);
      const s3 = await size();
      t.expect(s3.h > s1.h, 'the box stopped growing before 20 lines');
      t.expect(s3.sh > s3.ch + 10, '30 lines fit without scrolling: the box has no limit');
      const perLine = (s1.h - s0.h) / 3;
      const lines = Math.round((s3.h - s0.h) / perLine) + 3;
      t.expect(lines >= 19 && lines <= 21, 'the box is about ' + lines + ' lines tall, not 20');
      await t.shot('code-box', { full: true });
      t.ctx.note = 'heights ' + [s0.h, s1.h, s3.h].map(Math.round).join(' → ') + ' (about ' + lines + ' lines)';
    },
  },
  {
    id: 'rename-key', group: 'main', features: ['AUTO-L06'],
    title: 'A name → value list refuses to rename an entry to a name that\'s already there',
    run: async (t) => {
      await fresh(t, '#new/full');
      await t.click('button', 'Add step', { settle: 800 });
      await t.click('menuitem', 'HTTP request', { settle: 900 });
      await t.click('button', 'Add header', { settle: 600 });
      await t.click('button', 'Add header', { settle: 600 });
      const names = () => t.eval(`__km.all('textbox').filter((x)=>__km.name(x)==='Header name').map((x)=>x.value)`);
      const n0 = await names();
      t.expect(n0.length === 2 && n0[0] !== n0[1], 'two headers: ' + JSON.stringify(n0));
      // rename the second to the first's name
      await t.eval(`(()=>{const b=__km.all('textbox').filter((x)=>__km.name(x)==='Header name')[1]; b.focus(); b.select();})()`);
      await t.page.key('Backspace');
      await t.page.type(n0[0]);
      await t.press('Tab');
      await t.see('There is already a ' + n0[0] + '.');
      const n1 = await names();
      t.expect(JSON.stringify(n1) === JSON.stringify(n0), 'the names changed to ' + JSON.stringify(n1));
      await t.shot('rename-refused', { full: true });
      // a new name is fine
      await t.eval(`(()=>{const b=__km.all('textbox').filter((x)=>__km.name(x)==='Header name')[1]; b.focus(); b.select();})()`);
      await t.page.key('Backspace');
      await t.page.type('X-Kitmove');
      await t.press('Tab');
      await t.until(async () => (await names()).includes('X-Kitmove'), 'a new name is kept', 3000);
    },
  },
  {
    id: 'errors-in-place', group: 'errors', features: ['AUTO-02', 'AUTO-03', 'AUTO-38', 'AUTO-44', 'AUTO-L06'], timeout: 360,
    title: 'Errors show next to what failed (the row, the field, the editor, the run, the server), never in a toast',
    run: async (t) => {
      // Where an error's words are on screen: inside `near` and in an alert
      // there (in place), or in a toast. `near` is a CSS selector or ''.
      const where = (text, near) => t.eval(`(()=>{const out={toast:false,place:false,seen:[]};
        for (const el of document.querySelectorAll('body *')) {
          if (el.children.length || !(el.textContent||'').includes(${JSON.stringify(text)}) || !el.getClientRects().length) continue;
          out.seen.push(el.tagName);
          if (el.closest('.nb-toast')) { out.toast=true; continue; }
          if (el.closest('[role=alert]') && (!${JSON.stringify(near || '')} || el.closest(${JSON.stringify(near || '*')}))) out.place=true;
        } return out;})()`);
      const inPlace = async (what, text, near) => {
        const w = await t.until(async () => { const x = await where(text, near); return x.seen.length ? x : null; }, what + ': the error to show', 8000);
        t.expect(!w.toast, what + ': the error is in a toast');
        t.expect(w.place, what + ': the error isn\'t in an alert ' + (near ? 'in ' + near : 'on the page') + ' (' + JSON.stringify(w) + ')');
      };
      const noToast = async (what, re) => {
        const tx = await t.eval(`[...document.querySelectorAll('.nb-toast')].map(e=>e.textContent).join(' | ')`);
        t.expect(!re.test(tx), what + ': a toast says ' + tx);
      };
      // the heads-up before steps that do something real: go on
      const goOn = async () => {
        await t.sleep(900);
        if (await t.has('dialog', 'Before it runs')) await t.eval(`[...document.querySelectorAll('[role=dialog] .nb-foot button')].find((b)=>b.textContent==='Run').click()`);
      };
      await home(t);
      const a = await save(t, SAY_HELLO);
      const ROW = '[role=row][aria-label="Say hello"]';

      // the list: Duplicate and Run from a row's ⋯
      await t.intercept([{ cmd: 'automations.duplicate', action: 'fail', msg: 'KM duplicate failed' }]);
      await fresh(t);
      await t.click('button', 'More: Say hello', { settle: 400 });
      await t.click('menuitem', 'Duplicate', { settle: 900 });
      await inPlace('Duplicate in the list', 'KM duplicate failed', ROW);
      await t.shot('list-duplicate', { full: true });
      await t.intercept([{ cmd: 'automations.run', action: 'fail', msg: 'KM run failed' }]);
      await fresh(t);
      await t.click('button', 'More: Say hello', { settle: 400 });
      await t.click('menuitem', /^Run/, { settle: 400 });
      await goOn();
      await inPlace('Run in the list', 'KM run failed', ROW);

      // the editor: Duplicate, Run, and Run when saving first fails
      await t.intercept([{ cmd: 'automations.duplicate', action: 'fail', msg: 'KM duplicate failed' }]);
      await fresh(t, '#edit/' + a.id);
      await t.find('textbox', 'Automation name');
      await t.click('button', 'More', { settle: 400 });
      await t.click('menuitem', 'Duplicate', { settle: 900 });
      await inPlace('Duplicate in the editor', 'KM duplicate failed', '');
      await t.shot('editor-duplicate', { full: true });
      await t.intercept([{ cmd: 'automations.run', action: 'fail', msg: 'KM run failed' }]);
      await fresh(t, '#edit/' + a.id);
      await t.find('textbox', 'Automation name');
      await t.click('button', /^Run/, { settle: 400 });
      await goOn();
      await inPlace('Run in the editor', 'KM run failed', '');
      await t.intercept([{ cmd: 'automations.save', action: 'fail', msg: 'KM save failed' }]);
      await fresh(t, '#edit/' + a.id);
      await t.fill('textbox', 'Automation name', 'Say hello again');
      await t.click('button', /^Run/, { settle: 400 });
      await goOn();
      await inPlace('Run with a failed save', 'KM save failed', '');
      await noToast('Run with a failed save', /problem/i);
      await t.see('then run it again');
      await t.shot('editor-run-save', { full: true });
      await t.intercept([]);

      // a name → value list: renaming to a name that's there
      await fresh(t, '#new/full');
      await t.click('button', 'Add step', { settle: 800 });
      await t.click('menuitem', 'HTTP request', { settle: 900 });
      await t.click('button', 'Add header', { settle: 600 });
      await t.click('button', 'Add header', { settle: 600 });
      const hn = () => t.eval(`__km.all('textbox').filter((x)=>__km.name(x)==='Header name').map((x)=>x.value)`);
      const n0 = await hn();
      await t.eval(`(()=>{const b=__km.all('textbox').filter((x)=>__km.name(x)==='Header name')[1]; b.focus(); b.select();})()`);
      await t.page.key('Backspace');
      await t.page.type(n0[0]);
      await t.press('Tab');
      await inPlace('Renaming a header', 'There is already a ' + n0[0] + '.', '');
      t.expect(await t.eval(`__km.all('textbox').filter((x)=>__km.name(x)==='Header name')[1].getAttribute('aria-invalid')==='true'`), 'the header name isn\'t marked');
      await t.shot('rename-key', { full: true });

      // a run: Retry and Cancel run in its drawer
      const r1 = await exec(t, 'automations', 'run', { id: a.id, example: null, until: null, watching: false });
      t.expect(r1.status === 'ok', 'setup: run: ' + JSON.stringify(r1).slice(0, 200));
      await t.until(async () => ((await runs(t)) || []).some((x) => x.status === 'ok'), 'the run finishes', 20000);
      await t.intercept([{ cmd: 'automations.retry', action: 'fail', msg: 'KM retry failed' }]);
      await fresh(t, '#runs/' + r1.data.id);
      await t.click('button', 'Retry', { settle: 900 });
      await inPlace('Retry', 'KM retry failed', '[role=dialog]');
      await t.shot('run-retry', { full: true });
      const slow = await save(t, { name: 'Sleepy', description: 'd', steps: [{ id: 's1', name: 'Wait', kind: 'script', params: { shell: '', script: 'sleep 25', cwd: '', env: {} } }] });
      const r2 = await exec(t, 'automations', 'run', { id: slow.id, example: null, until: null, watching: false });
      t.expect(r2.status === 'ok', 'setup: run: ' + JSON.stringify(r2).slice(0, 200));
      await t.intercept([{ cmd: 'automations.cancel', action: 'fail', msg: 'KM cancel failed' }]);
      await fresh(t, '#runs/' + r2.data.id);
      await t.click('button', 'Cancel run', { settle: 900 });
      await inPlace('Cancel run', 'KM cancel failed', '[role=dialog]');

      // Connections: Connect and Sign in on a server's row
      const SV = { status: 'ok', servers: [
        { id: 'kmsrv1', name: 'KM server', transport: 'http', url: 'http://127.0.0.1:9/mcp', auth: { kind: 'none' }, status: { connected: false } },
        { id: 'kmsrv2', name: 'KM oauth', transport: 'http', url: 'http://127.0.0.1:9/mcp2', auth: { kind: 'oauth' }, status: { connected: false, needs_sign_in: true } }] };
      await t.intercept([{ cmd: 'automations.servers', action: 'fulfill', body: SV },
        { cmd: 'automations.connect', action: 'fail', msg: 'KM connect failed' },
        { cmd: 'automations.oauth_start', action: 'fail', msg: 'KM sign-in failed' }]);
      await fresh(t, '#connections');
      await t.find('row', /^KM server/);
      await t.shot('servers', { full: true });
      await t.eval(`[...[...document.querySelectorAll('[role=row]')].find(r=>/^KM server/.test(r.getAttribute('aria-label')||'')).querySelectorAll('button')].find(b=>b.textContent.trim()==='Connect').click()`);
      await inPlace('Connect', 'KM connect failed', '[role=row][aria-label^="KM server"]');
      await t.shot('server-connect', { full: true });
      await t.eval(`[...[...document.querySelectorAll('[role=row]')].find(r=>/^KM oauth/.test(r.getAttribute('aria-label')||'')).querySelectorAll('button')].find(b=>b.textContent.trim()==='Sign in').click()`);
      await inPlace('Sign in', 'KM sign-in failed', '[role=row][aria-label^="KM oauth"]');
      await t.intercept([]);

      // the catalog (triggers, steps, peers) didn't load: the editor says so
      await t.intercept([{ cmd: 'automations.catalog', action: 'fail', msg: 'KM catalog failed' }]);
      await fresh(t, '#new/full');
      await inPlace('The catalog', 'Couldn’t load the triggers, steps and machines to pick from.', '');
      await noToast('The catalog', /KM catalog failed/);
      await t.shot('catalog', { full: true });
      await t.intercept([]);

      // a recipe's chat address that isn't one
      await fresh(t, '#new');
      await t.click('button', /^Back up a folder every night/, { settle: 1500 });
      await t.click('option', 'This computer (/)', { settle: 1200 });
      await t.click('option', 'tmp', { settle: 1200 });
      await t.click('button', 'Use this folder', { settle: 1200 });
      await t.find('button', 'tmp');
      await t.click('option', 'This computer (/)', { settle: 1200 });
      await t.click('button', 'Use this folder', { settle: 1200 });
      await t.click('menuitem', /^Post to a chat if it fails/, { settle: 1000 });
      await t.fill('textbox', 'The chat’s webhook address', 'ftp://not-a-chat');
      await t.click('button', 'Use it', { settle: 900 });
      await inPlace('The chat address', 'It starts with https://', '');
      t.expect(await t.eval(`__km.all('textbox').find((x)=>__km.name(x)==='The chat’s webhook address').getAttribute('aria-invalid')==='true'`), 'the chat address isn\'t marked');
      await t.shot('chat-address', { full: true });
    },
  },
  // the theme rules every app on the kit keeps (core's themes.mjs)
  ...themeTasks(PAGE),
];
