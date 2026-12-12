// S334-4 (#56, F-AGENT-1, F-AGENT-4): an agent's tools are the functions the mod exports, the same
// calls the page makes. Every call of the page names an exported function, the page reaches blog-based
// by no other way, and the calls F-AGENT-1 and F-AGENT-4 list are among them, so an agent gets the
// same results and refusals as the page. Reads ui/app.js and wit/world.wit; opens no browser.
const fs = require('fs');
const path = require('path');
const name = 'regress_S334_page_calls_are_tools';
const ui = process.argv[2] || path.join(__dirname, '..', '..', 'ui');
const app = fs.readFileSync(path.join(ui, 'app.js'), 'utf8');
const wit = fs.readFileSync(path.join(__dirname, '..', '..', 'wit', 'world.wit'), 'utf8');
const f = [];

// The exported functions: `<iface>.<fn>` for each `export <iface>;` of the world.
const exported = new Set();
const ifaces = [...wit.matchAll(/^\s*export\s+([a-z-]+)\s*;/gm)].map((m) => m[1]);
for (const iface of ifaces) {
  const body = (wit.match(new RegExp('interface ' + iface + ' \\{([\\s\\S]*?)\\n\\}')) || [])[1] || '';
  for (const m of body.matchAll(/^\s*%?([a-z-]+)\s*:\s*(?:async\s+)?func\b/gm)) exported.add(iface + '.' + m[1]);
}
const calls = new Set([...app.matchAll(/\bcall\('([a-z-]+\.[a-z-]+)'/g)].map((m) => m[1]));

if (calls.size === 0) f.push('no call found in app.js');
for (const c of calls) if (!exported.has(c)) f.push('the page calls ' + c + ', which no tool offers'); // F-AGENT-1, F-AGENT-4
// The page's one way in: its `call` wrapper over watane.call.
const ways = app.match(/watane\.call\(|\bfetch\(|XMLHttpRequest|WebSocket|EventSource|sendBeacon/g) || [];
if (ways.join() !== 'watane.call(') f.push('the page reaches blog-based other than by one watane.call: ' + ways.join(', '));
const agent1 = ['posts.list', 'posts.read', 'posts.diff', 'posts.write']; // F-AGENT-1
const agent4 = ['publish.choose', 'publish.publish', 'publish.site', 'publish.archive', // F-AGENT-4
  'following.follow', 'following.refresh', 'following.writers', 'following.read'];
for (const c of agent1.concat(agent4)) {
  if (!exported.has(c)) f.push(c + ' is not a tool');
  if (!calls.has(c)) f.push(c + ' is not a call of the page');
}

if (f.length) { console.log('FAIL ' + name + '\n- ' + f.join('\n- ')); process.exit(1); }
console.log('ok ' + name);
