function sleep(ms) { return new Promise(function(r) { setTimeout(r, ms); }); }
async function until(f, t) { t = t || 8000; var t0 = Date.now(); while (Date.now() - t0 < t) { try { var v = f(); if (v) return v; } catch (e) {} await sleep(80); } throw new Error('timeout waiting: ' + f.toString().slice(0, 120)); }
function q(s, root) { return (root || document).querySelector(s); }
function qa(s, root) { return [].slice.call((root || document).querySelectorAll(s)); }
function byText(sel, text) { return qa(sel).filter(function(e) { return e.offsetParent !== null && (e.textContent || '').replace(/\s+/g, ' ').trim().indexOf(text) !== -1; })[0]; }
async function click(sel, text) { var e = await until(function() { return text ? byText(sel, text) : qa(sel).filter(function(x) { return x.getClientRects().length; })[0]; }); e.click(); await sleep(250); return e; }
function setVal(el, v) { el.focus(); el.value = v; el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); }
async function expandAll() {
  for (var n = 0; n < 40; n++) {
    var c = qa('.au-caret[aria-expanded="false"], .au-opts[aria-expanded="false"]').filter(function(x) { return x.getClientRects().length; })[0];
    if (!c) return;
    c.click(); await sleep(150);
  }
}
async function menuItem(text) { await click('.au-mi', text); }
async function focusIn(sel) { var e = await until(function() { return qa(sel).filter(function(x) { return x.getClientRects().length; })[0]; }); e.focus(); e.dispatchEvent(new MouseEvent('mouseenter', { bubbles: true })); e.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })); await sleep(250); }
