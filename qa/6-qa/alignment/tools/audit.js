// 6-QA alignment audit, run in the page. Returns {fails, info, gaps, sigs}.
// A1 baselines, A2 control heights, A3 edges, A4 borders, A5 icons, A6 gaps,
// A7 overflow/overlap; A8 is done across states from `sigs`.
(function() {
  var W = window.innerWidth, H = window.innerHeight;
  var zoom = parseFloat(document.body.style.zoom || '1') || 1;
  // Under body zoom, Chrome may report rects zoomed (S = zoom) or not (S = 1); font metrics from
  // the canvas are unzoomed, so they are scaled by S, and the window is W * S / zoom wide in rect units.
  var S = document.body.offsetWidth ? document.body.getBoundingClientRect().width / document.body.offsetWidth : 1;
  S = Math.abs(S - zoom) < 0.05 * zoom ? zoom : 1;
  var VW = W * S / zoom, VH = H * S / zoom;
  var T = S; // tolerances are in CSS px
  var fails = [], info = [], gaps = {}, sigs = {};
  var cv = document.createElement('canvas').getContext('2d');
  var fm = {};
  function metrics(cs) {
    var f = cs.fontStyle + ' ' + cs.fontWeight + ' ' + cs.fontSize + ' ' + cs.fontFamily;
    if (!fm[f]) { cv.font = f; var m = cv.measureText('Hxg'); var x = cv.measureText('x');
      fm[f] = { asc: m.fontBoundingBoxAscent * S, desc: m.fontBoundingBoxDescent * S, xh: x.actualBoundingBoxAscent * S }; }
    return fm[f];
  }
  function R(el) { var r = el.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; }
  function shown(el) {
    if (!(el instanceof Element)) return false;
    var r = el.getBoundingClientRect(); if (r.width < 0.5 || r.height < 0.5) return false;
    var cs = getComputedStyle(el); if (cs.visibility === 'hidden' || cs.display === 'none' || +cs.opacity === 0) return false;
    if (el.closest('[aria-hidden="true"]') && el.tagName.toLowerCase() !== 'svg' && !el.closest('svg')) return false;
    return true;
  }
  function inflow(el) { var p = getComputedStyle(el).position; return p !== 'absolute' && p !== 'fixed'; }
  function desc(el) {
    var s = el.tagName.toLowerCase();
    var c = [].filter.call(el.classList, function(x) { return /^au-|^ss-|^popupcard|^navbar|^titlebar|^nb-|^card|^title|^mydialog/.test(x); });
    if (c.length) s += '.' + c.join('.');
    var t = (el.getAttribute('aria-label') || el.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 40);
    if (t) s += ' "' + t + '"';
    var p = el.parentElement, pc = '';
    while (p && !pc) { pc = [].filter.call(p.classList || [], function(x) { return /^au-/.test(x); })[0] || ''; p = p.parentElement; }
    return (pc ? pc + ' > ' : '') + s;
  }
  function key(el) {
    var c = [].filter.call(el.classList, function(x) { return /^au-/.test(x) && !/^au-(hl|open|sel|bad|hover|collapsed|dirty|details|showhelp)$/.test(x); });
    return el.tagName.toLowerCase() + (c.length ? '.' + c.sort().join('.') : '');
  }
  function fail(rule, el, msg) { fails.push({ rule: rule, el: el ? desc(el) : '', msg: msg }); }
  // First line of text inside el: {baseline, top, bottom, cx}
  function firstText(el, skipKeys) {
    var tag = el.tagName.toLowerCase();
    if ((tag === 'input' && !/checkbox|radio|hidden/.test(el.type)) || tag === 'select') {
      if (tag === 'input' && !el.value && !el.placeholder) return null;
      var cs = getComputedStyle(el), m = metrics(cs), r = el.getBoundingClientRect();
      var top = r.top + parseFloat(cs.borderTopWidth) + parseFloat(cs.paddingTop);
      var bot = r.bottom - parseFloat(cs.borderBottomWidth) - parseFloat(cs.paddingBottom);
      var ch = m.asc + m.desc, t0 = top + (bot - top - ch) / 2;
      return { baseline: t0 + m.asc, top: t0, bottom: t0 + ch, el: el };
    }
    if (tag === 'textarea' || tag === 'svg') return null;
    var tw = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, { acceptNode: function(n) {
      if (!n.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
      var p = n.parentElement; if (!p || !shown(p) || p.closest('svg') || (skipKeys && p.closest('.au-k'))) return NodeFilter.FILTER_REJECT;
      return NodeFilter.FILTER_ACCEPT; } });
    var n = tw.nextNode(); if (!n) {
      // an input inside (a field wrapper)
      var inp = el.querySelector('input:not([type=checkbox]):not([type=radio]):not([type=hidden]), select');
      return inp && shown(inp) ? firstText(inp) : null;
    }
    var rg = document.createRange(); rg.selectNodeContents(n);
    var rs = rg.getClientRects(); if (!rs.length) return null;
    var rr = rs[0], m2 = metrics(getComputedStyle(n.parentElement));
    return { baseline: rr.bottom - m2.desc, top: rr.top, bottom: rr.bottom, xh: m2.xh, el: n.parentElement, node: n };
  }
  var all = [].slice.call(document.querySelectorAll('.au-page, .au-page *, .au-dlg, .au-dlg *, .au-menu, .au-menu *, .au-pop, .au-pop *, .mydialog, .mydialog *'))
    .filter(function(e) { return !e.closest('svg') || e.tagName.toLowerCase() === 'svg'; }).filter(shown);
  // dedupe
  all = all.filter(function(e, i) { return all.indexOf(e) === i; });
  var CONTROL = 'button:not(.au-starter):not(.au-mi):not(.au-kindrow):not(.au-tplrow):not(.au-choice), select, input:not([type=checkbox]):not([type=radio]):not([type=hidden]), .au-seg, a.au-btn';

  // ---------- rows: children of flex-row / grid containers grouped into lines
  function lines(kids) {
    var out = [];
    kids.forEach(function(k) {
      var r = R(k), placed = false;
      for (var i = 0; i < out.length && !placed; i++) {
        var L = out[i], ov = Math.min(L.b, r.b) - Math.max(L.t, r.t);
        if (ov > 0.5 * Math.min(L.b - L.t, r.h)) { L.items.push(k); L.t = Math.min(L.t, r.t); L.b = Math.max(L.b, r.b); placed = true; }
      }
      if (!placed) out.push({ t: r.t, b: r.b, items: [k] });
    });
    return out;
  }
  function kit(e) { return !!e.closest('.navbar, .titlebar') && !e.closest('.au-tbsw'); }
  all.forEach(function(el) {
    if (el.tagName.toLowerCase() === 'svg') return;
    var cs = getComputedStyle(el);
    var isRow = (/flex/.test(cs.display) && /row/.test(cs.flexDirection)) || /grid/.test(cs.display);
    var kids = [].slice.call(el.children).filter(function(k) { return shown(k) && inflow(k); });
    if (isRow && kids.length >= 2) {
      lines(kids).forEach(function(L) {
        if (L.items.length < 2) return;
        // A1
        var bs = L.items.map(function(k) { var t = firstText(k); return t ? { k: k, b: t.baseline } : null; }).filter(Boolean);
        // dialog heads (and the run panel's head) centre their controls on the title block, like Applications' ⚙ Settings (the reference)
        if (bs.length >= 2 && !el.classList.contains('au-dlg-head') && !el.classList.contains('au-rd-head')) {
          var mn = Math.min.apply(null, bs.map(function(x) { return x.b; })), mx = Math.max.apply(null, bs.map(function(x) { return x.b; }));
          if (mx - mn > 1.01 * T) fail('A1', el, 'baselines differ by ' + (mx - mn).toFixed(1) + 'px: ' + bs.map(function(x) { return desc(x.k).slice(0, 60) + ' @' + x.b.toFixed(1); }).join(' | '));
        }
        // A2
        var cs2 = L.items.map(function(k) { return k.matches(CONTROL) ? k : null; }).filter(Boolean);
        if (cs2.length >= 2) {
          var hs = cs2.map(function(k) { return Math.round(R(k).h * 2) / 2; });
          if (Math.max.apply(null, hs) - Math.min.apply(null, hs) > 0.6) fail('A2', el, 'controls in one row differ in height: ' + cs2.map(function(k, i) { return desc(k).slice(0, 50) + '=' + hs[i]; }).join(' | '));
        }
        // A6 horizontal gaps between neighbours
        var srt = L.items.slice().sort(function(a, b) { return R(a).l - R(b).l; });
        for (var i = 1; i < srt.length; i++) {
          var g = Math.round((R(srt[i]).l - R(srt[i - 1]).r) * 2) / 2, kk = 'h ' + key(el) + ': ' + key(srt[i - 1]) + ' → ' + key(srt[i]);
          (gaps[kk] = gaps[kk] || {})[g] = (gaps[kk][g] || 0) + 1;
        }
      });
    }
    // vertical stacks: block flow or flex column
    var isCol = (/flex/.test(cs.display) && /column/.test(cs.flexDirection)) || (/block|flow-root|list-item/.test(cs.display));
    if (isCol && kids.length >= 2) {
      var pr = R(el);
      var pcl = pr.l + parseFloat(cs.borderLeftWidth) + parseFloat(cs.paddingLeft), pcr = pr.r - parseFloat(cs.borderRightWidth) - parseFloat(cs.paddingRight);
      for (var i = 1; i < kids.length; i++) {
        var a = R(kids[i - 1]), b = R(kids[i]);
        if (b.t + 0.5 < a.b) continue; // side by side or overlapping (A7 handles overlap)
        var g = Math.round((b.t - a.b) * 2) / 2, kk = 'v ' + key(el) + ': ' + key(kids[i - 1]) + ' → ' + key(kids[i]);
        (gaps[kk] = gaps[kk] || {})[g] = (gaps[kk][g] || 0) + 1;
        // A4 double border where stacked boxes meet
        var csa = getComputedStyle(kids[i - 1]), csb = getComputedStyle(kids[i]);
        if (!kit(el) && g < 0.5 && parseFloat(csa.borderBottomWidth) > 0 && csa.borderBottomStyle !== 'none' && parseFloat(csb.borderTopWidth) > 0 && csb.borderTopStyle !== 'none')
          fail('A4', kids[i], 'double border: ' + desc(kids[i - 1]).slice(0, 60) + ' bottom meets its top');
      }
      // A3: full-width children share left and right edges
      // only boxes that draw an edge (a border or a background) can show a misaligned edge
      var drawn = function(k) { var c = getComputedStyle(k); return (parseFloat(c.borderLeftWidth) > 0 && c.borderLeftStyle !== 'none') || (parseFloat(c.borderRightWidth) > 0 && c.borderRightStyle !== 'none') || !/rgba\(0, 0, 0, 0\)|transparent/.test(c.backgroundColor) || k.classList.contains('au-table'); };
      var full = kids.filter(function(k) { var r = R(k); return r.w >= 0.9 * (pcr - pcl) && drawn(k); });
      if (full.length >= 2) {
        // a child that bleeds with negative margins (a table's hover rows) keeps its layout edge
        var ml = function(k) { var m = parseFloat(getComputedStyle(k).marginLeft); return m < 0 ? m : 0; };
        var mr = function(k) { var m = parseFloat(getComputedStyle(k).marginRight); return m < 0 ? m : 0; };
        var ls = full.map(function(k) { return R(k).l - ml(k); }), rs = full.map(function(k) { return R(k).r + mr(k); });
        if (Math.max.apply(null, ls) - Math.min.apply(null, ls) > 1.01 || Math.max.apply(null, rs) - Math.min.apply(null, rs) > 1.01)
          fail('A3', el, 'full-width children edges: ' + full.map(function(k) { var r = R(k); return desc(k).slice(0, 40) + ' ' + r.l.toFixed(1) + '–' + r.r.toFixed(1); }).join(' | '));
      }
    }
    // A7 overlap of in-flow siblings (inline boxes that wrap have overlapping bounding boxes; skip them)
    for (var i = 0; i < kids.length; i++) for (var j = i + 1; j < kids.length; j++) {
      if (getComputedStyle(kids[i]).display === 'inline' || getComputedStyle(kids[j]).display === 'inline') continue;
      var a = R(kids[i]), b = R(kids[j]);
      var ow = Math.min(a.r, b.r) - Math.max(a.l, b.l), oh = Math.min(a.b, b.b) - Math.max(a.t, b.t);
      if (ow > 1 && oh > 1) fail('A7', el, 'siblings overlap ' + ow.toFixed(1) + '×' + oh.toFixed(1) + ': ' + desc(kids[i]).slice(0, 50) + ' / ' + desc(kids[j]).slice(0, 50));
    }
    // A4: a child's border on the parent's bordered edge
    ['Top', 'Bottom', 'Left', 'Right'].forEach(function(S) {
      if (kit(el)) return;
      if (!(parseFloat(cs['border' + S + 'Width']) > 0) || cs['border' + S + 'Style'] === 'none' || /transparent|rgba\(0, 0, 0, 0\)/.test(cs['border' + S + 'Color'])) return;
      var pr = R(el), inner = { Top: pr.t + parseFloat(cs.borderTopWidth), Bottom: pr.b - parseFloat(cs.borderBottomWidth), Left: pr.l + parseFloat(cs.borderLeftWidth), Right: pr.r - parseFloat(cs.borderRightWidth) }[S];
      if (parseFloat(cs['padding' + S]) > 0) return;
      kids.forEach(function(k) {
        var kc = getComputedStyle(k);
        if (!(parseFloat(kc['border' + S + 'Width']) > 0) || kc['border' + S + 'Style'] === 'none' || /rgba\(0, 0, 0, 0\)/.test(kc['border' + S + 'Color'])) return;
        var kr = R(k), edge = { Top: kr.t, Bottom: kr.b, Left: kr.l, Right: kr.r }[S];
        if (Math.abs(edge - inner) < 0.6) fail('A4', k, 'double border on the ' + S.toLowerCase() + ' edge with its parent ' + desc(el).slice(0, 50));
      });
    });
  });

  // ---------- A2: every single-line control's height
  all.filter(function(e) { return e.matches(CONTROL) && !e.closest('svg'); }).forEach(function(e) {
    var h = Math.round(R(e).h * 2) / 2;
    if (h !== 34) { var k = 'control ' + key(e) + ' h=' + h; info.push(k); }
  });

  // ---------- A4: border styles per component (within this state); collected for A8 too
  var bstyle = {};
  all.forEach(function(e) {
    var cs = getComputedStyle(e);
    var b = ['Top', 'Right', 'Bottom', 'Left'].map(function(S) { var w = parseFloat(cs['border' + S + 'Width']); return w > 0 && cs['border' + S + 'Style'] !== 'none' ? w + ' ' + cs['border' + S + 'Color'] : '-'; }).join(', ');
    var rad = cs.borderRadius;
    if (kit(e) || e.closest('.mydialog') || e.matches('.au-choice-box, .au-radio')) return; // the kit's confirm is Marc's; radios differ by :checked
    if (b === '-, -, -, -' && rad === '0px') return;
    var k = key(e);
    (bstyle[k] = bstyle[k] || {})[b + ' / r ' + rad] = desc(e).slice(0, 60);
  });
  Object.keys(bstyle).forEach(function(k) { var v = Object.keys(bstyle[k]); if (v.length > 1 && !/:focus/.test(k)) fail('A4', null, k + ' has ' + v.length + ' border styles: ' + v.join(' ; ')); });

  // ---------- A5 icons
  all.filter(function(e) { return e.tagName.toLowerCase() === 'svg' && !e.closest('.au-empty-icon') && !e.matches('.au-empty-icon'); }).forEach(function(s) {
    var p = s.parentElement; if (!p) return;
    var btn = s.closest('button, a, [role=button], [role=menuitem]');
    var text = btn ? (btn.textContent || '').trim() : '';
    var sr = R(s);
    if (btn && !text) {
      var br = R(btn), cs = getComputedStyle(btn);
      var cx = (br.l + br.r) / 2, cy = (br.t + br.b) / 2, sx = (sr.l + sr.r) / 2, sy = (sr.t + sr.b) / 2;
      if (Math.abs(cx - sx) > 0.51 * T || Math.abs(cy - sy) > 0.51 * T) fail('A5', btn, 'icon off centre by ' + (sx - cx).toFixed(2) + ', ' + (sy - cy).toFixed(2));
      return;
    }
    // icon beside text: centre on the text line's centre
    var host = btn || p;
    var t = firstText(host, true); // an icon centres on the main text, not on a key beside it
    if (!t || !t.node) return;
    var tr = R(t.el);
    if (Math.min(sr.b, t.bottom) - Math.max(sr.t, t.top) <= 0) return; // not on the same line
    var lc = (t.top + t.bottom) / 2, sy2 = (sr.t + sr.b) / 2;
    if (Math.abs(lc - sy2) > 1.01 * T) fail('A5', host, '(' + (s.getAttribute('class') || 'svg') + ' beside "' + t.node.nodeValue.trim().slice(0, 12) + '") icon centre ' + sy2.toFixed(1) + ' vs text line centre ' + lc.toFixed(1) + ' (' + (sy2 - lc).toFixed(1) + 'px)');
  });
  // same icon size among sibling buttons
  all.forEach(function(el) {
    var ics = [].slice.call(el.children).filter(shown).map(function(k) { var s = k.matches('button') ? k.querySelector(':scope > svg') : null; return s && shown(s) ? Math.round(R(s).w) : null; }).filter(function(x) { return x != null; });
    if (ics.length >= 2 && Math.max.apply(null, ics) !== Math.min.apply(null, ics)) fail('A5', el, 'icon sizes differ among sibling buttons: ' + ics.join(', '));
  });

  // ---------- A6 keys: 8px after the label, on its baseline
  all.filter(function(e) { return e.classList.contains('au-k'); }).forEach(function(k) {
    var prev = k.previousSibling;
    while (prev && prev.nodeType === 3 && !prev.nodeValue.trim()) prev = prev.previousSibling;
    if (!prev) return;
    var pr;
    if (prev.nodeType === 3) { var rg = document.createRange(); rg.selectNodeContents(prev); var rs = rg.getClientRects(); pr = rs[rs.length - 1]; }
    else if (shown(prev)) pr = prev.getBoundingClientRect(); else return;
    if (!pr) return;
    var kr = R(k);
    if (kr.t >= pr.bottom - 1) return; // wrapped onto its own line
    var g = kr.l - pr.right;
    if (Math.abs(g - 8 * T) > 0.6 * T) fail('A6', k, 'key gap ' + g.toFixed(1) + 'px (8 expected)');
    var kb = firstText(k), lb = prev.nodeType === 3 ? { baseline: pr.bottom - metrics(getComputedStyle(prev.parentElement)).desc } : firstText(prev);
    if (kb && lb && Math.abs(kb.baseline - lb.baseline) > 1.01 * T) fail('A1', k, 'key baseline ' + (kb.baseline - lb.baseline).toFixed(1) + 'px off its label');
  });

  // ---------- A7 overflow
  var se = document.scrollingElement || document.documentElement; var sb = document.body;
  if (sb.scrollWidth > W + 1) fail("A7", null, "body scrolls horizontally: " + sb.scrollWidth + " > " + W);
  if (se.scrollWidth > W + 1) fail('A7', null, 'page scrolls horizontally: ' + se.scrollWidth + ' > ' + W);
  document.querySelectorAll('.au-scroll, .au-dlg-body, .au-side, .au-rd-body').forEach(function(s) {
    if (shown(s) && s.scrollWidth > s.clientWidth + 1 && getComputedStyle(s).overflowX !== 'visible') fail('A7', s, 'scrolls horizontally: ' + s.scrollWidth + ' > ' + s.clientWidth);
  });
  function clipRect(e) {
    var r = R(e), p = e.parentElement;
    while (p && p !== document.body) {
      var cs = getComputedStyle(p);
      if (cs.overflowX !== 'visible' || cs.overflowY !== 'visible') {
        var q = R(p);
        if (cs.overflowX !== 'visible') { r.l = Math.max(r.l, q.l); r.r = Math.min(r.r, q.r); }
        if (cs.overflowY !== 'visible') { r.t = Math.max(r.t, q.t); r.b = Math.min(r.b, q.b); }
      }
      if (cs.position === 'fixed') break;
      p = p.parentElement;
    }
    return r;
  }
  all.forEach(function(e) {
    if (e.closest('svg')) return;
    var r = clipRect(e);
    if (r.r <= r.l || r.b <= r.t) return;
    if (r.l < -0.5 || r.r > VW + 0.5) fail('A7', e, 'outside the window horizontally: ' + r.l.toFixed(1) + '–' + r.r.toFixed(1) + ' of ' + VW);
    if (e.matches('.au-dlg, .au-menu, .au-pop, .mydialog') && (r.t < -0.5 || r.b > VH + 0.5)) fail('A7', e, 'popup outside the window vertically: ' + r.t.toFixed(1) + '–' + r.b.toFixed(1) + ' of ' + VH);
    // content spilling out of a cell or a name line into its neighbour
    if (e.matches('.au-cell, .au-nk, .au-name, .au-head-left, .au-dlg-hl, .au-rd-title, .au-step-head, .au-lbl') && getComputedStyle(e).overflowX === 'visible' && !e.querySelector('.au-pop') && e.scrollWidth > e.clientWidth + 1)
      fail('A7', e, 'content overflows its box by ' + (e.scrollWidth - e.clientWidth) + 'px');
    // text cut without an ellipsis
    var cs = getComputedStyle(e);
    if (e.scrollWidth > e.clientWidth + 1 && cs.overflowX === 'hidden' && cs.textOverflow !== 'ellipsis' && [].some.call(e.childNodes, function(n) { return n.nodeType === 3 && n.nodeValue.trim(); }))
      fail('A7', e, 'text cut without an ellipsis (' + e.scrollWidth + ' > ' + e.clientWidth + ')');
  });

  // ---------- details switch: off shows no hint or key
  var root = document.querySelector('.au-page');
  if (root && !root.classList.contains('au-details')) {
    all.filter(function(e) { return (e.classList.contains('au-hint') || e.classList.contains('au-k')) && !e.closest('.au-dlg.au-details'); }).forEach(function(e) { fail('details', e, 'shown with details off'); });
  }

  // ---------- A5 rows: switches, dots and icon buttons sit on the row's first text line
  all.filter(function(e) { return e.classList.contains('au-row'); }).forEach(function(row) {
    var cell = [].filter.call(row.children, function(k) { return k.classList.contains('au-cell') && shown(k); })[0];
    var t = cell && firstText(cell); if (!t) return;
    var lc = (t.top + t.bottom) / 2;
    [].forEach.call(row.children, function(k) {
      if (!shown(k) || !k.matches('.au-tg, .au-iconbtn, .au-dot')) return;
      var r = R(k), c = (r.t + r.b) / 2;
      if (Math.abs(c - lc) > 1.01 * T) fail('A5', k, 'row control centre ' + (c - lc).toFixed(1) + 'px off the first text line (' + desc(row).slice(0, 40) + ')');
    });
  });

  // ---------- signatures for A8
  var SIG = ['.au-st', '.au-chip', '.au-more', '.au-btn', '.au-in', '.au-h2', '.au-count', '.au-desc', '.au-lbl', '.au-thead > span', '.au-row', '.au-name', '.au-sub',
    '.au-dlg-head', '.au-dlg-title', '.au-dlg-sub', '.au-dlg-foot', '.au-dlg-close', '.au-dlg-body', '.au-menu', '.au-mi', '.au-k', '.au-tg', '.au-tglabel', '.au-card', '.au-seg', '.au-code', '.au-link', 'div.au-hint', '.au-dot', '.au-sec-lbl', '.au-dlg-sec-t', '.au-iconbtn'];
  SIG.forEach(function(sel) {
    all.filter(function(e) { return e.matches(sel); }).forEach(function(e) {
      var cs = getComputedStyle(e);
      var s = [Math.round(R(e).h * 2) / 2 + 'h', cs.fontFamily.split(',')[0], cs.fontSize, cs.fontWeight, cs.lineHeight, cs.letterSpacing, cs.color, cs.backgroundColor,
        cs.borderTopWidth + ' ' + cs.borderTopColor, cs.borderRadius, cs.paddingTop + ' ' + cs.paddingRight + ' ' + cs.paddingBottom + ' ' + cs.paddingLeft].join(' | ');
      var k = sel + ' ' + key(e);
      (sigs[k] = sigs[k] || {})[s] = desc(e).slice(0, 60);
    });
  });
  var errs = window.__xss ? ['window.__xss = ' + window.__xss] : [];
  return JSON.stringify({ fails: fails, info: info.filter(function(x, i, a) { return a.indexOf(x) === i; }), gaps: gaps, sigs: sigs, xss: errs, n: all.length });
})()
