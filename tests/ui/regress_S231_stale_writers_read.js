// Review S231 P1.1: a `writers` answer asked before the refreshes does not end the check
// (the `n >= checkingFrom` guard in ui/app.js).
const { run } = require('./stub');
run('regress_S231_stale_writers_read', async (p) => {
  const f = [];
  const note = () => p.evaluate(() => document.querySelector('#check-note').textContent);
  await p.evaluate(() => {
    window.__writers.push({ id: 'w1', address: 'github:a/b@main', name: '', posts: [], waiting: false, reading: false, error: null });
    const orig = window.watane.call;
    let hold = false;
    window.watane.call = (fn, args) => {
      if (fn === 'following.writers' && hold) {
        hold = false;
        const snap = JSON.parse(JSON.stringify(window.__writers));
        return new Promise((resolve) => { window.__late = () => resolve(snap); });
      }
      if (fn === 'following.refresh') { hold = true; window.__sendChanged(); }
      return orig(fn, args);
    };
  });
  await p.click('#check');
  await p.waitForFunction(() => /Checking/.test(document.querySelector('#check-note').textContent));
  await p.waitForFunction(() => typeof window.__late === 'function');
  await p.evaluate(() => window.__late());
  await p.waitForTimeout(200);
  if (await note() !== 'Checking… new posts show as they arrive.') f.push('a late writers answer ended the check: ' + JSON.stringify(await note()));
  return f;
});
