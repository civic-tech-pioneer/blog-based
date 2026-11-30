const { chromium } = require('/opt/node22/lib/node_modules/playwright');
const fs = require('fs');
const path = require('path');
const ui = process.argv[2] || path.join(__dirname, '..', '..', 'ui');
const stub = `
window.__posts = { p1: ['# T\\n\\none\\n'] };
let handler = null;
window.__writes = [];
window.watane = {
  call(fn, args) {
    const P = window.__posts;
    const sum = (id) => ({ id, title: 'T', version: P[id].length });
    if (fn === 'posts.list') return Promise.resolve(Object.keys(P).map(sum));
    if (fn === 'posts.read') {
      const all = P[args.id]; const v = args.version == null ? all.length : args.version;
      return Promise.resolve({ ok: { id: args.id, version: v, latest: all.length, title: 'T', text: all[v - 1] } });
    }
    if (fn === 'posts.write') { window.__writes.push(args.text); P[args.id].push(args.text); return Promise.resolve({ ok: sum(args.id) }); }
    return Promise.reject({ code: 'x', message: 'no ' + fn });
  },
  on(h) { handler = h; h({ type: 'changed' }); },
};
window.__agentWrites = (text) => { window.__posts.p1.push(text); handler({ type: 'changed' }); };
`;
(async () => {
  const b = await chromium.launch();
  const p = await b.newPage();
  await p.route('http://mod.test/**', (route) => {
    const u = new URL(route.request().url());
    if (u.pathname === '/watane.js') return route.fulfill({ contentType: 'text/javascript', body: stub });
    const f = u.pathname === '/' ? 'index.html' : u.pathname.slice(1);
    const type = f.endsWith('.js') ? 'text/javascript' : f.endsWith('.css') ? 'text/css' : 'text/html';
    return route.fulfill({ contentType: type, body: fs.readFileSync(path.join(ui, f)) });
  });
  await p.goto('http://mod.test/', { waitUntil: 'domcontentloaded' });
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#text').value === '# T\n\none\n');
  await p.fill('#text', 'PERSON EDIT');
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  const s = await p.evaluate(() => ({ text: document.querySelector('#text').value,
    readOnly: document.querySelector('#text').readOnly, saveDisabled: document.querySelector('#save').disabled }));
  const failures = [];
  if (s.text !== 'PERSON EDIT') failures.push('edits lost: ' + JSON.stringify(s.text));
  if (s.readOnly) failures.push('textarea is read-only after another writer saved');
  if (s.saveDisabled) failures.push('Save is disabled after another writer saved');
  if (!s.saveDisabled) {
    await p.click('#save'); await p.waitForTimeout(300);
    const w = await p.evaluate(() => ({ writes: window.__writes, n: window.__posts.p1.length }));
    if (w.n !== 3 || w.writes[0] !== 'PERSON EDIT') failures.push('Save did not make v3 with the person text: ' + JSON.stringify(w));
  }
  await b.close();
  if (failures.length) { console.log('FAIL regress_S213_stale_edits_locked\n- ' + failures.join('\n- ')); process.exit(1); }
  console.log('ok regress_S213_stale_edits_locked');
})().catch((e) => { console.error(e); process.exit(1); });
