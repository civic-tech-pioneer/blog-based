// S299 AC1 (#42 P2.1): a 250-character unbroken text in the alert line, the check note and the
// followed heading wraps inside its box at 360 px; the page does not widen.
const { run } = require('./stub');
run('regress_S299_wraps', async (p) => {
  const f = [];
  const long = 'github:' + 'x'.repeat(243);
  await p.setViewportSize({ width: 360, height: 800 });
  const widens = () => p.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  // The alert line: a rejected follow shows its message there.
  await p.evaluate((m) => { const c = window.watane.call; window.watane.call = (fn, a) => (fn === 'following.follow' ? Promise.reject({ code: 'x', message: m }) : c(fn, a)); }, long);
  await p.fill('#address', 'nonsense');
  await p.click('#follow button');
  await p.waitForFunction(() => document.querySelector('#error').textContent !== '');
  if (await widens()) f.push('#error: a long message widens the page');
  await p.evaluate(() => { document.querySelector('#error').textContent = ''; });
  // The check note: a writer whose read failed is named there.
  await p.evaluate((m) => {
    window.__writers.push({ id: 'w1', address: m, name: m, posts: [{ id: 'a1', title: 'y'.repeat(250), version: 1 }], waiting: false, error: null });
    window.__refreshes = [{ kept: 0, remaining: 0, error: 'z'.repeat(250) }];
  }, long);
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent.startsWith('Could not check'));
  if (await widens()) f.push('#check-note: a long note widens the page');
  // The followed heading: a long title, measured alone (the check note emptied first; #49).
  await p.evaluate(() => { document.querySelector('#check-note').textContent = ''; });
  await p.evaluate(() => { const c = window.watane.call; window.watane.call = (fn, a) => (fn === 'following.read' ? Promise.resolve({ ok: { post: { id: 'a1', version: 1, latest: 1, title: 'y'.repeat(250), text: 't' }, changed: false } }) : c(fn, a)); });
  await p.click('#writers li li button');
  await p.waitForFunction(() => !document.querySelector('#followed-heading').hidden);
  if (await widens()) f.push('#followed-heading: a long heading widens the page');
  return f;
});
