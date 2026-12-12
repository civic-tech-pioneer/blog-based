// F-FOLLOW-4, F-KEEP-1: the page's pending note is local to that page.
const { run } = require('./stub');
run('regress_S335_reopen_mid_read', async (p) => {
  const failures = [];
  await p.fill('#address', 'github:alice/notes@main');
  await p.click('#follow button');
  await p.waitForSelector('#writers .writer');
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent.startsWith('Checking'));
  await p.evaluate(() => {
    window.__writers[0].waiting = true;
    window.__writers[0].reading = true;
    sessionStorage.setItem('stub-writers', JSON.stringify(window.__writers));
  });
  await p.reload({ waitUntil: 'domcontentloaded' });
  await p.waitForSelector('#writers .writer');
  if ((await p.locator('#check-note').textContent()).includes('Checking')) failures.push('stale checking note after reopen');
  if (await p.evaluate(() => window.__calls.some((c) => c.fn === 'following.refresh'))) failures.push('check restarted on reopen');
  await p.evaluate(() => { window.__refreshes = [{ kept: 1, remaining: 0, error: null }]; });
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent === 'Checked.');
  return failures;
});
