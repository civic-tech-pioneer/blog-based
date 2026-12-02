// S264 AC3 to AC5 (F-LOOK-2): in light and in dark, with every view filled, text reaches 4.5:1 and
// field edges and the focus ring 3:1 on the page's own resolved colours; every control is at least
// 32 px high and shows a 2 px outline when Tab reaches it; difference lines carry "+ " or "- ".
// The alert line (#error) is shown too. The page ground is var(--bg) under a blurred aurora
// (body::before), so each colour is composited over each of --bg, --aur-1, --aur-2 and --aur-3:
// text never sits on bare aurora, and a translucent Drift card lets it through.
const { run } = require('./stub');
run('regress_S264_look', async (p) => {
  const f = [];
  // Fill every view: two versions and a difference, the agent's steps, a writer and a followed post.
  await p.evaluate(() => {
    const call = window.watane.call;
    window.watane.call = (fn, args) => fn === 'posts.diff'
      ? Promise.resolve({ ok: [{ change: 'same', text: '# T' }, { change: 'removed', text: 'one' }, { change: 'added', text: 'two' }] })
      : call(fn, args);
    window.__writers.push({ id: 'w1', address: 'github:bob/blog@main', name: 'Bob', posts: [{ id: 'a1', title: 'Hello', version: 2 }], waiting: false, error: null });
    window.__agentWrites('# T\n\ntwo\n');
  });
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelectorAll('#from option').length === 2);
  await p.click('#compare');
  await p.waitForSelector('#diff .added');
  await p.click('#site');
  await p.waitForFunction(() => !document.querySelector('#steps').hidden);
  await p.click('#writers li li button');
  await p.waitForFunction(() => !document.querySelector('#followed-text').hidden);
  // Last, a failed call shows the alert line.
  await p.evaluate(() => {
    const call = window.watane.call;
    window.watane.call = (fn, args) => fn === 'publish.archive' ? Promise.resolve({ err: 'the archive could not be built' }) : call(fn, args);
  });
  await p.click('#download');
  await p.waitForFunction(() => document.querySelector('#error').textContent !== '');
  if (!(await p.$eval('#error', (e) => e.getClientRects().length > 0))) f.push('#error is not shown');

  // Colour helpers for both measurements below: window.__look.
  await p.evaluate(() => {
    const cv = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    // Any CSS colour (rgb, oklab, color()) to [r, g, b, a] with a in 0..1.
    const rgba = (css) => { cv.clearRect(0, 0, 1, 1); cv.fillStyle = '#000'; cv.fillStyle = css; cv.fillRect(0, 0, 1, 1);
      const d = cv.getImageData(0, 0, 1, 1).data; return [d[0], d[1], d[2], d[3] / 255]; };
    const over = (top, under) => top.slice(0, 3).map((c, i) => c * top[3] + under[i] * (1 - top[3])).concat(1);
    // The page grounds, resolved in the current scheme: var(--bg) and each aurora colour.
    const grounds = () => ['--bg', '--aur-1', '--aur-2', '--aur-3']
      .map((v) => [v, rgba(getComputedStyle(document.documentElement).getPropertyValue(v).trim())]);
    // The colour behind el over the ground: its own and its ancestors' backgrounds, composited.
    const behind = (el, ground) => {
      const layers = [];
      for (let e = el; e && e !== document.documentElement; e = e.parentElement) {
        const c = rgba(getComputedStyle(e).backgroundColor);
        if (c[3] > 0) layers.push(c);
        if (c[3] === 1) break;
      }
      return layers.reverse().reduce((under, top) => over(top, under), ground);
    };
    const lum = (c) => { const [r, g, b] = c.slice(0, 3).map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
    const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((m, n) => n - m); return (x + 0.05) / (y + 0.05); };
    window.__look = { rgba, over, grounds, behind, ratio };
  });

  const rows = await p.$$eval('#diff div', (ds) => ds.map((d) => [d.className, d.textContent]));
  for (const [cls, text] of rows) {
    const sign = { added: '+ ', removed: '- ', same: '  ' }[cls];
    if (!sign || !text.startsWith(sign)) f.push('difference line ' + JSON.stringify([cls, text]) + ' lacks its sign');
  }
  if (!rows.some(([c]) => c === 'added') || !rows.some(([c]) => c === 'removed')) f.push('difference has no added and removed line');

  for (const scheme of ['light', 'dark']) {
    await p.emulateMedia({ colorScheme: scheme });
    // Drift's buttons fade their background (150 ms): measure once it has settled.
    await p.evaluate(() => Promise.all([document.fonts.ready, new Promise((r) => setTimeout(r, 400))]));
    f.push(...(await p.evaluate((scheme) => {
      const out = [];
      const { rgba, over, grounds, behind, ratio } = window.__look;
      const name = (el) => el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + (el.className && typeof el.className === 'string' ? '.' + el.className.split(' ').join('.') : '');
      const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
      // Text: every shown element with its own text, but disabled controls (WCAG 1.4.3 exempts them).
      for (const el of document.querySelectorAll('body *')) {
        if (!shown(el) || el.closest(':disabled') || ['SCRIPT', 'OPTION'].includes(el.tagName)) continue;
        const own = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
        if (!own && !['INPUT', 'TEXTAREA', 'SELECT'].includes(el.tagName)) continue;
        // Opacity of the element and its ancestors fades the text into what is behind it.
        let fade = 1;
        for (let e = el; e; e = e.parentElement) fade *= Number(getComputedStyle(e).opacity);
        const ink = rgba(getComputedStyle(el).color);
        for (const [g, ground] of grounds()) {
          const bg = behind(el, ground);
          const r = ratio(over(ink.slice(0, 3).concat(ink[3] * fade), bg), bg);
          if (r < 4.5) out.push(scheme + ': text of ' + name(el) + ' ' + r.toFixed(2) + ':1 over ' + g);
        }
      }
      // Field edges 3:1 against what is behind the field.
      for (const el of document.querySelectorAll('input, select, textarea')) {
        if (!shown(el) || el.disabled) continue;
        for (const [g, ground] of grounds()) {
          const bg = behind(el.parentElement, ground);
          const r = ratio(over(rgba(getComputedStyle(el).borderTopColor), bg), bg);
          if (r < 3) out.push(scheme + ': edge of ' + name(el) + ' ' + r.toFixed(2) + ':1 over ' + g);
        }
      }
      // 32 px controls.
      for (const el of document.querySelectorAll('button, input, select, textarea')) {
        if (shown(el) && el.getBoundingClientRect().height < 32) out.push(scheme + ': ' + name(el) + ' is ' + el.getBoundingClientRect().height + ' px high');
      }
      return out;
    }, scheme)));

    // Tab through every control: each shows a 2 px outline at 3:1 against what is behind it on each ground.
    // Start before the first control: Tab goes on from the focused heading.
    await p.evaluate(() => { const h = document.querySelector('h1'); h.tabIndex = -1; h.focus(); h.removeAttribute('tabindex'); });
    const seen = new Set();
    for (let i = 0; i < 60; i++) {
      await p.keyboard.press('Tab');
      const got = await p.evaluate(() => {
        const el = document.activeElement;
        if (!el || el === document.body) return null;
        const s = getComputedStyle(el);
        const { rgba, over, grounds, behind, ratio } = window.__look;
        // The ring is drawn outside the control, over what is behind its parent, on each ground.
        const ring = rgba(s.outlineColor);
        const worst = Math.min(...grounds().map(([, ground]) => { const bg = behind(el.parentElement, ground); return ratio(over(ring, bg), bg); }));
        return { id: el.id || el.tagName + ':' + (el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 20), style: s.outlineStyle, width: parseFloat(s.outlineWidth), ratio: worst };
      });
      if (!got || seen.has(got.id)) break;
      seen.add(got.id);
      if (got.style === 'none' || got.width < 2) f.push(scheme + ': no focus ring on ' + got.id + ' (' + got.style + ' ' + got.width + 'px)');
      if (got.ratio < 3) f.push(scheme + ': focus ring of ' + got.id + ' ' + got.ratio.toFixed(2) + ':1');
    }
    if (seen.size < 15) f.push(scheme + ': Tab reached only ' + seen.size + ' controls');
  }
  return f;
});
