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
  ...themeRules,
};

const PAGE = '/automations/index.html';
const SAY_HELLO = { name: 'Say hello', description: 'd', steps: [{ id: 's1', name: 'Device id', kind: 'command', params: { lib: 'app', ctl: 'app', cmd: 'deviceid' } }] };

async function home(t, hash = '', opts = {}) {
  await t.open(PAGE + hash, { settle: 2000, ...opts });
  if (await t.has('button', 'Not now')) await t.click('button', 'Not now');
  await t.find('tab', 'Automations');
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
      for (const tab of ['Automations', 'Runs', 'Credentials', 'Connections']) await t.find('tab', tab);
      await t.find('checkbox', 'Show details');
      await t.shot('start', { full: true });
    },
  },
  {
    id: 'tabs', group: 'main', features: ['AUTO-37', 'AUTO-42', 'AUTO-44', 'AUTO-L01'],
    title: 'Each tab opens from a click and from its address; Back goes to the last one',
    run: async (t) => {
      await home(t);
      await t.click('tab', 'Runs', { settle: 1200 });
      await t.until(() => t.eval(`location.hash === '#runs'`), 'Runs is at #runs');
      await t.find('heading', 'Runs');
      await t.find('combobox', 'Automation');
      await t.find('combobox', 'Status');
      await t.shot('runs-empty', { full: true });
      await t.click('tab', 'Credentials', { settle: 1200 });
      await t.until(() => t.eval(`location.hash === '#credentials'`), 'Credentials is at #credentials');
      await t.find('button', 'Add credential');
      await t.shot('credentials-empty', { full: true });
      await t.click('tab', 'Connections', { settle: 1200 });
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
      await t.find('button', 'Back to Automations');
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
    title: 'The list: a row with its sentence and switch; On, Run now, Duplicate and Delete from ⋮',
    run: async (t) => {
      await home(t);
      const a = await save(t, SAY_HELLO);
      await home(t);
      await t.find('heading', 'Automations');
      await t.find('table', 'Automations');
      for (const c of ['Name', 'Trigger', 'Last run', 'Next run', 'On']) await t.find('columnheader', c);
      await t.find('row', /^Say hello/);
      t.expect((await t.state('checkbox', 'Say hello is on')).checked, 'a new automation is off');
      await t.shot('one', { full: true });
      // AUTO-02: off at once
      await t.click('checkbox', 'Say hello is on', { settle: 1200 });
      await t.until(async () => (await list(t)).some((x) => x.id === a.id && x.enabled === false), 'the switch turns it off');
      // AUTO-03: Run now from ⋮, even when off
      await t.click('button', 'More: Say hello', { settle: 600 });
      await t.shot('menu');
      await t.click('menuitem', /^Run( now)?$/, { settle: 1500 });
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
      await t.click('checkbox', 'Show details', { settle: 800 });
      await t.shot('editor-details', { full: true });
      await home(t, '#edit/' + a.id);
      t.expect((await t.state('checkbox', 'Show details')).checked, 'Show details is not remembered');
      // change the name, then leave: Leave without saving?
      const box = await t.eval(`(()=>{const i=__km.all('textbox').find(x=>x.value==='Say hello'); if(!i) return null; i.focus(); i.select(); return __km.name(i);})()`);
      t.expect(box !== null, 'no box holds the name');
      await t.page.type('Say hello again');
      await t.click('tab', 'Runs', { settle: 900 });
      await t.find('alertdialog', 'Leave without saving?');
      await t.shot('leave-ask');
      await t.click('button', 'Stay', { settle: 600 });
      await t.gone('alertdialog', 'Leave without saving?');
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
  // the theme rules every app on the kit keeps (core's themes.mjs)
  ...themeTasks(PAGE),
];
