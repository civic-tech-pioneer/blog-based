// The page under a stubbed /watane.js: posts live in window.__posts (id -> texts, v1 first);
// window.__agentWrites(text) saves a new version of p1 as an agent would and sends `changed`.
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const stub = `
window.__posts = { p1: ['# T\\n\\none\\n'] };
let handler = null;
let next = 2;
window.__writes = [];
window.__calls = [];
window.__cur = { backend: null, name: '', address: null };
window.__writers = JSON.parse(sessionStorage.getItem('stub-writers') || '[]');
window.__refreshes = [{ kept: 0, remaining: 1, error: null }];
window.__pendingRefreshes = {};
window.__writersReadCount = 0;
window.__rejectWriterReadAt = 0;
window.__publishErr = null;
window.__archive = 'TARDATA';
window.watane = {
  call(fn, args) {
    const P = window.__posts;
    // The title as the logic makes it (lib.rs title): the first non-empty line, without leading #.
    const title = (t) => t.split('\\n').map((l) => l.trim().replace(/^#+/, '').trim()).find((l) => l) || 'Untitled';
    const sum = (id) => ({ id, title: title(P[id][P[id].length - 1]), version: P[id].length });
    if (fn === 'posts.list') return Promise.resolve(Object.keys(P).map(sum));
    if (fn === 'posts.read') {
      const all = P[args.id]; const v = args.version == null ? all.length : args.version;
      return Promise.resolve({ ok: { id: args.id, version: v, latest: all.length, title: title(all[v - 1]), text: all[v - 1] } });
    }
    if (fn === 'posts.write') {
      window.__writes.push(args.text);
      const id = args.id == null ? 'p' + next++ : args.id;
      (P[id] = P[id] || []).push(args.text);
      return Promise.resolve({ ok: sum(id) });
    }
    window.__calls.push({ fn, args });
    if (fn === 'publish.current') return Promise.resolve(window.__cur);
    if (fn === 'publish.choose') { window.__cur = { backend: args.backend, name: args.name, address: 'https://x.test/' }; return Promise.resolve({ ok: {} }); }
    if (fn === 'publish.publish') return Promise.resolve(window.__publishErr ? { err: window.__publishErr } : { ok: sum(args.id) });
    if (fn === 'publish.site') return Promise.resolve({ ok: { files: 3, 'archive-sha256': 'abc123', 'archive-bytes': 5, steps: ['Step one', 'Step two'] } });
    if (fn === 'publish.archive') return Promise.resolve({ ok: 'blog-based-archive:' + btoa(window.__archive) });
    if (fn === 'following.follow') { const w = { id: 'w1', address: args.address, name: 'Alice', posts: [{ id: 'a1', title: '<img src=x onerror=window.__pwned=1>', version: 2 }], waiting: false, error: null }; window.__writers.push(w); return Promise.resolve({ ok: w }); }
    if (fn === 'following.writers') {
      window.__writersReadCount++;
      if (window.__writersReadCount === window.__rejectWriterReadAt) return Promise.reject({ message: 'writer list unavailable' });
      return Promise.resolve(JSON.parse(JSON.stringify(window.__writers)));
    }
    if (fn === 'following.refresh') {
      const r = window.__refreshes.shift() || { kept: 0, remaining: 0, error: null };
      const w = window.__writers.find((x) => x.id === args.writer);
      if (w && r.addPost) w.posts.push(r.addPost);
      if (w && r.error) w.error = r.error;
      if (r.reject) return Promise.reject({ message: r.reject });
      if (r.remaining && !r.error) return new Promise((resolve) => { window.__pendingRefreshes[args.writer] = resolve; });
      return Promise.resolve({ ok: r });
    }
    if (fn === 'following.read') return Promise.resolve({ ok: { post: { id: args.id, version: args.version, latest: 2, title: '<img src=x onerror=window.__pwned=1>', text: '<b>body</b>' }, changed: args.version === 1 } });
    if (fn === 'posts.diff') return Promise.resolve({ ok: [] });
    return Promise.reject({ code: 'x', message: 'no ' + fn });
  },
  on(h) { handler = h; h({ type: 'changed' }); },
};
window.__sendChanged = () => handler({ type: 'changed' });
// Settle an awaited refresh for the named writer.
window.__readEnds = (id, error) => { const w = window.__writers.find((x) => x.id === id); w.error = error || null; const resolve = window.__pendingRefreshes[id]; if (resolve) { delete window.__pendingRefreshes[id]; resolve({ ok: { kept: 0, remaining: 0, error: w.error } }); } handler({ type: 'changed' }); };
window.__agentWrites = (text) => { window.__posts.p1.push(text); handler({ type: 'changed' }); };
`;

// Opens the page of the folder `ui` (default: the mod's ui/) with the stub; returns { browser, page }.
async function openPage(ui) {
  ui = ui || path.join(__dirname, '..', '..', 'ui');
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  const page = await browser.newPage();
  await page.route('http://mod.test/**', (route) => {
    const u = new URL(route.request().url());
    if (u.pathname === '/watane.js') return route.fulfill({ contentType: 'text/javascript', body: stub });
    const f = u.pathname === '/' ? 'index.html' : u.pathname.slice(1);
    const type = f.endsWith('.js') ? 'text/javascript' : f.endsWith('.css') ? 'text/css' : 'text/html';
    return route.fulfill({ contentType: type, body: fs.readFileSync(path.join(ui, f)) });
  });
  await page.goto('http://mod.test/', { waitUntil: 'domcontentloaded' });
  return { browser, page };
}

// Runs a test body (page -> list of failures) and reports in the S213 test's format.
function run(name, body) {
  (async () => {
    const { browser, page } = await openPage(process.argv[2]);
    let failures;
    try { failures = await body(page); } finally { await browser.close(); }
    if (failures.length) { console.log('FAIL ' + name + '\n- ' + failures.join('\n- ')); process.exit(1); }
    console.log('ok ' + name);
  })().catch((e) => { console.error(e); process.exit(1); });
}

module.exports = { openPage, run };
