const { run } = require('./stub');
run('regress_S335_check_shows_kept', async (p) => {
  const f = [];
  await p.evaluate(() => {
    window.__writers.push({ id: 'w1', address: 'github:a/b@main', name: 'Alice', posts: [], waiting: false, error: null });
    window.__refreshes = [{ kept: 0, remaining: 1, error: null }];
  });
  await p.click('#check');
  await p.waitForFunction(() => /Checking/.test(document.querySelector('#check-note').textContent));
  await p.click('#check');
  if (await p.evaluate(() => window.__calls.filter((c) => c.fn === 'following.refresh').length) !== 1) f.push('second click started another refresh');
  await p.evaluate(() => {
    window.__writers[0].posts.push({ id: 'p1', title: 'Kept', version: 1 });
    window.__sendChanged();
  });
  await p.waitForFunction(() => document.querySelector('#writers').textContent.includes('Kept'));
  if (!/Checking/.test(await p.locator('#check-note').textContent())) f.push('note ended while read pending');
  await p.evaluate(() => window.__readEnds('w1', null));
  await p.waitForFunction(() => document.querySelector('#check-note').textContent === 'Checked.');
  await p.evaluate(() => sessionStorage.setItem('stub-writers', JSON.stringify(window.__writers)));
  await p.reload();
  await p.waitForFunction(() => document.querySelector('#writers').textContent.includes('Kept'));
  if (!await p.locator('#writers').textContent().then((s) => s.includes('Kept'))) f.push('kept post vanished on reload');
  return f;
});
