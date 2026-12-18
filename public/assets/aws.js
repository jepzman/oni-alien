/* AWS Cert Prep: UI layer. Runs after each manual's own study.js / practice.js and only reads what they leave behind
   (checkbox state, .done classes, the bank in localStorage), so the study logic stays the manual's own.
   Adds: theme switch, collapsible topic cards, contents sidebar with scroll-spy and per-section progress, progress dashboard,
   "continue where you left off", keyboard shortcuts, mobile dock, runner progress bar. The same file drives the hub page. */
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var $$ = function (sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); };
  var get = function (k) { try { return JSON.parse(localStorage.getItem(k)); } catch (e) { return null; } };
  var put = function (k, v) { try { localStorage.setItem(k, JSON.stringify(v)); } catch (e) { } };
  var esc = function (s) { return String(s).replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; }); };

  /* ---------- theme: auto -> light -> dark ---------- */
  (function theme() {
    var btn = $('themeBtn'); if (!btn) return;
    var modes = ['auto', 'light', 'dark'], icon = { auto: 'Auto', light: 'Light', dark: 'Dark' };
    var cur = function () { return document.documentElement.dataset.theme || 'auto'; };
    var paint = function () { var m = cur(); btn.textContent = icon[m]; btn.setAttribute('aria-label', 'Colour theme: ' + m + '. Click to change.'); btn.title = 'Colour theme: ' + m; };
    btn.addEventListener('click', function () {
      var next = modes[(modes.indexOf(cur()) + 1) % 3];
      if (next === 'auto') { delete document.documentElement.dataset.theme; try { localStorage.removeItem('aws-theme'); } catch (e) { } }
      else { document.documentElement.dataset.theme = next; try { localStorage.setItem('aws-theme', next); } catch (e) { } }
      paint();
    });
    paint();
  })();

  if (document.body.classList.contains('hub')) return hub();
  manual();

  /* ================================================================= hub */
  function hub() {
    var best = null;
    $$('.mcard').forEach(function (c) {
      var d = c.dataset, studied = 0;
      var st = get(d.kind === 'blob' ? d.study : null);
      if (d.kind === 'blob') { var done = (st && st.done) || {}; studied = Object.keys(done).filter(function (k) { return done[k]; }).length; }
      else { var dn = get(d.study + 'done') || {}; studied = Object.keys(dn).filter(function (k) { return dn[k]; }).length; }
      var B = get(d.bank) || {}, seen = Object.keys(B.q || {}).length, mocks = B.mocks || [];
      c.querySelector('.s-studied').textContent = studied;
      c.querySelector('.s-seen').textContent = seen;
      if (mocks.length) c.querySelector('.s-mock').textContent = Math.round(100 * mocks[0].c / mocks[0].n) + '%';
      var topics = +d.topics || 1;
      c.querySelector('.mc-bar i').style.width = Math.min(100, Math.round(100 * studied / topics)) + '%';
      if (studied || seen) c.querySelector('[data-open]').textContent = 'Continue';
    });
    var last = get('aws:last');
    var box = $('hubLast');
    if (last && last.href && box) { box.hidden = false; box.innerHTML = 'Pick up where you left off: <a href="' + esc(last.href) + '">' + esc(last.code + ' · ' + last.name) + '</a>'; }
  }

  /* ================================================================= manual */
  function manual() {
    var A = window.AWS || {}, body = document.body;
    var topics = $$('article.topic'), boxes = $$('[data-done]');
    var lastKey = 'aws:last';

    /* ----- collapsible topic cards ----- */
    var setOpen = function (t, on) {
      t.classList.toggle('open', on);
      var lab = t.querySelector('.lab'); if (lab) lab.setAttribute('aria-expanded', on ? 'true' : 'false');
    };
    var topicName = function (t) { var h = t.querySelector('.lab h3'); var r = t.querySelector('.rx'); return (r ? r.textContent.trim() + ' ' : '') + (h ? h.textContent.trim() : t.id); };
    var remember = function (t) {
      put(lastKey, { cert: A.key, code: A.code, id: t.id, name: (t.querySelector('.lab h3') || {}).textContent || t.id, href: location.pathname + '#' + t.id });
    };
    topics.forEach(function (t) {
      var lab = t.querySelector('.lab'); if (!lab) return;
      var st = document.createElement('span'); st.className = 'st'; st.textContent = 'Studied';
      var ch = document.createElement('span'); ch.className = 'chev'; ch.setAttribute('aria-hidden', 'true');
      lab.appendChild(st); lab.appendChild(ch);
      lab.setAttribute('role', 'button'); lab.tabIndex = 0; lab.setAttribute('aria-expanded', 'false');
      if (t.id) lab.setAttribute('aria-controls', t.id);
      var toggle = function () {
        var on = !t.classList.contains('open'); setOpen(t, on);
        if (on) { remember(t); var r = lab.getBoundingClientRect(); if (r.top < 70) window.scrollTo({ top: window.scrollY + r.top - 76 }); }
        refresh();
      };
      lab.addEventListener('click', toggle);
      lab.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggle(); } });
      var cb = t.querySelector('[data-done]');
      var sync = function () { t.classList.toggle('studied', !!(cb && cb.checked)); };
      if (cb) { cb.addEventListener('change', sync); sync(); }
    });
    /* section tools: expand / collapse all */
    $$('section.part').forEach(function (s) {
      var ts = $$('article.topic', s); if (ts.length < 2) return;
      var tools = document.createElement('div'); tools.className = 'sec-tools';
      tools.innerHTML = '<button type="button" class="ib" data-x="1">Expand all</button><button type="button" class="ib" data-x="0">Collapse all</button>';
      tools.addEventListener('click', function (e) { var b = e.target.closest('button'); if (!b) return; ts.forEach(function (t) { setOpen(t, b.dataset.x === '1'); }); });
      ts[0].parentNode.insertBefore(tools, ts[0]);
    });
    /* anything that scrolls to a card opens it first */
    var reveal = function (el) { var t = el && el.closest && el.closest('article.topic'); if (t && !t.classList.contains('open')) { setOpen(t, true); remember(t); } };
    var nativeScroll = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function () { reveal(this); return nativeScroll.apply(this, arguments); };
    document.addEventListener('click', function (e) {
      var a = e.target.closest && e.target.closest('a[href^="#"]'); if (!a) return;
      var id = a.getAttribute('href').slice(1); if (!id) return;
      reveal(document.getElementById(id));
    }, true);
    var fromHash = function () { if (location.hash.length > 1) { var el = document.getElementById(decodeURIComponent(location.hash.slice(1))); reveal(el); if (el) setTimeout(function () { el.scrollIntoView({ block: 'start', behavior: 'instant' }); }, 30); } };
    window.addEventListener('hashchange', fromHash); fromHash();
    /* printing shows every card */
    window.addEventListener('beforeprint', function () { topics.forEach(function (t) { t.dataset.wasOpen = t.classList.contains('open') ? '1' : ''; setOpen(t, true); }); });
    window.addEventListener('afterprint', function () { topics.forEach(function (t) { setOpen(t, !!t.dataset.wasOpen); }); });

    /* ----- search: few hits open themselves ----- */
    var q = $('q');
    if (q) {
      q.addEventListener('input', function () {
        if (!q.value.trim()) return;
        var hits = topics.filter(function (t) { return !t.classList.contains('hide'); });
        if (hits.length && hits.length <= 4) hits.forEach(function (t) { setOpen(t, true); });
      });
      q.addEventListener('keydown', function (e) { if (e.key === 'Escape' && q.value) { q.value = ''; q.dispatchEvent(new Event('input')); } });
    }
    document.addEventListener('keydown', function (e) {
      if (e.key !== '/' || e.ctrlKey || e.metaKey || e.altKey) return;
      var t = e.target; if (t && /^(input|textarea|select)$/i.test(t.tagName)) return;
      if (body.classList.contains('runner-open')) return;
      e.preventDefault(); if (q) { q.focus(); q.select(); }
    });

    /* ----- contents sidebar ----- */
    var toc = $('toc'), scrim = $('scrim'), menu = $('menuBtn');
    var setToc = function (on) { toc.classList.toggle('open', on); scrim.hidden = !on; menu.setAttribute('aria-expanded', on ? 'true' : 'false'); };
    menu.addEventListener('click', function () { setToc(!toc.classList.contains('open')); });
    $('tocClose').addEventListener('click', function () { setToc(false); });
    scrim.addEventListener('click', function () { setToc(false); });
    toc.addEventListener('click', function (e) { if (e.target.closest('a[href^="#"]')) setToc(false); });
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && toc.classList.contains('open')) setToc(false); });
    var items = {}; $$('.ti[data-sec]', toc).forEach(function (a) { items[a.dataset.sec] = a; });
    var spy = new IntersectionObserver(function (es) {
      es.forEach(function (en) {
        if (!en.isIntersecting) return;
        $$('.ti[aria-current]', toc).forEach(function (a) { a.removeAttribute('aria-current'); });
        var a = items[en.target.id]; if (!a) return;
        a.setAttribute('aria-current', 'true');
        var r = a.getBoundingClientRect(), tr = toc.getBoundingClientRect();
        if (r.top < tr.top + 40 || r.bottom > tr.bottom - 40) toc.scrollTop += r.top - tr.top - tr.height / 3;
      });
    }, { rootMargin: '-25% 0px -65% 0px' });
    Object.keys(items).forEach(function (id) { var s = $(id); if (s) spy.observe(s); });

    /* dock + continue */
    var openTopic = function (t) { if (!t) return; setOpen(t, true); remember(t); t.scrollIntoView({ block: 'start' }); refresh(); };
    var lastTopic = function () { var l = get(lastKey); return l && l.cert === A.key && l.id ? $(l.id) : null; };
    var nextTopic = function () { return topics.filter(function (t) { var c = t.querySelector('[data-done]'); return c && !c.checked; })[0] || null; };
    var go = function () { openTopic(lastTopic() || nextTopic() || topics[0]); };
    $('dockToc').addEventListener('click', function () { setToc(true); });
    $('dockGo').addEventListener('click', go);
    $('dockTop').addEventListener('click', function () { window.scrollTo({ top: 0 }); });
    $('dContinue').addEventListener('click', function () { openTopic(lastTopic()); });
    $('dNext').addEventListener('click', function () { openTopic(nextTopic()); });

    /* reading bar */
    var bar = $('readBar'), ticking = false;
    var onScroll = function () { ticking = false; var h = document.documentElement; var m = h.scrollHeight - h.clientHeight; bar.style.width = (m > 0 ? Math.min(100, 100 * h.scrollTop / m) : 0) + '%'; };
    window.addEventListener('scroll', function () { if (!ticking) { ticking = true; requestAnimationFrame(onScroll); } }, { passive: true }); onScroll();

    /* ----- dashboard + sidebar counts ----- */
    var secs = $$('section.part').map(function (s) { return { id: s.id, t: $$('article.topic', s).filter(function (t) { return t.querySelector('[data-done]'); }) }; }).filter(function (s) { return s.t.length; });
    var pool = window.POOL || [], byId = {}; pool.forEach(function (p) { byId[p.id] = p; });
    var dn = A.domains || {};
    function refresh() {
      var studied = boxes.filter(function (b) { return b.checked; }).length, total = boxes.length || 1;
      $('dStudied').textContent = studied; $('dTotal').textContent = 'of ' + boxes.length;
      var pct = Math.round(100 * studied / total);
      $('dRing').style.setProperty('--p', pct); $('dRingTxt').textContent = pct + '%';
      var items2 = $$('.quiz,.drill'), answered = items2.filter(function (x) { return x.classList.contains('done'); }).length;
      $('dQuizNote').textContent = items2.length ? answered + ' of ' + items2.length + ' topic questions answered' : '';
      secs.forEach(function (s) {
        var a = items[s.id]; if (!a) return;
        var n = s.t.filter(function (t) { var c = t.querySelector('[data-done]'); return c && c.checked; }).length;
        var tc = a.querySelector('.tc'), tb = a.querySelector('.tb');
        tc.hidden = tb.hidden = false; tc.textContent = n === s.t.length ? '✓ ' + n + '/' + s.t.length : n + '/' + s.t.length;
        tb.firstElementChild.style.width = Math.round(100 * n / s.t.length) + '%'; a.classList.toggle('full', n === s.t.length);
      });
      /* question bank */
      var B = get(body.dataset.bank) || {}, bq = B.q || {}, ids = Object.keys(bq).filter(function (k) { return byId[k]; });
      var S = 0, C = 0, dom = {};
      ids.forEach(function (k) { var e = bq[k], d = byId[k].d; S += e.s; C += e.c; dom[d] = dom[d] || [0, 0]; dom[d][0] += e.c; dom[d][1] += e.s; });
      $('dSeen').textContent = ids.length; $('dBank').textContent = 'of ' + pool.length;
      $('dSeenBar').style.width = (pool.length ? Math.round(100 * ids.length / pool.length) : 0) + '%';
      $('dAcc').textContent = S ? Math.round(100 * C / S) + '%' : '–';
      $('dAccNote').textContent = S ? C + ' right of ' + S + ' answers' : 'Answer a few questions to start';
      var m = (B.mocks || [])[0];
      if (m) { $('dMock').textContent = Math.round(100 * m.c / m.n) + '%'; $('dMockNote').textContent = new Date(m.t).toLocaleDateString() + (m.timed ? ' · timed' : ' · untimed') + ' · ' + m.c + '/' + m.n; }
      var wrap = $('dDom'), rows = $('dDomRows');
      var keys = Object.keys(dom).sort(function (a, b) { return a - b; });
      wrap.hidden = !keys.length;
      if (keys.length) rows.innerHTML = keys.map(function (d) {
        var p = Math.round(100 * dom[d][0] / dom[d][1]);
        return '<div class="drow' + (p < 70 ? ' weak' : '') + '"><span>' + esc(d + ' · ' + (dn[d] || '')) + ' <b>' + p + '%</b></span><div class="bar"><i style="width:' + p + '%"></i></div></div>';
      }).join('');
      /* buttons */
      var lt = lastTopic(), nt = nextTopic();
      $('dContinue').hidden = !lt; if (lt) $('dContinue').textContent = 'Continue: ' + topicName(lt);
      $('dNext').hidden = !nt || nt === lt; if (nt) $('dNext').textContent = 'Next unstudied: ' + topicName(nt);
    }
    var pending = 0;
    var later = function () { clearTimeout(pending); pending = setTimeout(refresh, 40); };
    document.addEventListener('change', later);
    document.addEventListener('click', later);
    window.addEventListener('storage', later);
    window.addEventListener('pageshow', later);
    var prog = $('prog'); if (prog) new MutationObserver(later).observe(prog, { childList: true, characterData: true, subtree: true });
    refresh();

    /* ----- runner: progress bar, lock page scroll, hide dock ----- */
    var runner = $('runner'), rpos = $('rPos'), rprog = $('rProg');
    var paintRun = function () {
      var open = runner.classList.contains('open'); body.classList.toggle('runner-open', open);
      var m = /(\d+)\s*\/\s*(\d+)/.exec(rpos.textContent);
      rprog.style.width = m ? Math.round(100 * (+m[1]) / (+m[2])) + '%' : (rpos.textContent.trim() === 'Results' ? '100%' : '0');
      if (!open) later();
    };
    new MutationObserver(paintRun).observe(runner, { attributes: true, attributeFilter: ['class'] });
    new MutationObserver(paintRun).observe(rpos, { childList: true, characterData: true, subtree: true });
  }
})();
