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
window.watane = {
  call(fn, args) {
    const P = window.__posts;
    const sum = (id) => ({ id, title: 'T', version: P[id].length });
    if (fn === 'posts.list') return Promise.resolve(Object.keys(P).map(sum));
    if (fn === 'posts.read') {
      const all = P[args.id]; const v = args.version == null ? all.length : args.version;
      return Promise.resolve({ ok: { id: args.id, version: v, latest: all.length, title: 'T', text: all[v - 1] } });
    }
    if (fn === 'posts.write') {
      window.__writes.push(args.text);
      const id = args.id == null ? 'p' + next++ : args.id;
      (P[id] = P[id] || []).push(args.text);
      return Promise.resolve({ ok: sum(id) });
    }
    if (fn === 'posts.diff') return Promise.resolve({ ok: [] });
    return Promise.reject({ code: 'x', message: 'no ' + fn });
  },
  on(h) { handler = h; h({ type: 'changed' }); },
};
window.__agentWrites = (text) => { window.__posts.p1.push(text); handler({ type: 'changed' }); };
`;

// Opens the page of the folder `ui` (default: the mod's ui/) with the stub; returns { browser, page }.
async function openPage(ui) {
  ui = ui || path.join(__dirname, '..', '..', 'ui');
  const browser = await chromium.launch();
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
