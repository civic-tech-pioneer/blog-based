// #23: the Check note with no writer, with a refresh that errs, and while checking; S231 (#33): it
// says "Checking…" until the last read ends, then "Checked." (or what could not be checked).
const { run } = require('./stub');
run('regress_S224_check_note', async (p) => {
  const f = [];
  const note = () => p.evaluate(() => document.querySelector('#check-note').textContent);
  const refreshes = () => p.evaluate(() => window.__calls.filter((c) => c.fn === 'following.refresh').length);
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent !== '');
  if (await note() !== 'No writers to check.') f.push('no writers: ' + JSON.stringify(await note()));
  if (await refreshes() !== 0) f.push('asked a refresh with no writer');
  await p.evaluate(() => { window.__writers.push({ id: 'w1', address: 'github:a/b@main', name: 'Alice', posts: [], waiting: false, reading: false, error: null });
    window.__refreshes = [{ kept: 0, remaining: 0, error: 'boom' }]; });
  await p.click('#check');
  await p.waitForFunction(() => /Could not/.test(document.querySelector('#check-note').textContent));
  if (await note() !== 'Could not check: github:a/b@main: boom') f.push('error: ' + JSON.stringify(await note()));
  await p.evaluate(() => { window.__refreshes = [{ kept: 0, remaining: 1, error: null }]; });
  await p.click('#check');
  await p.waitForFunction(() => /Checking/.test(document.querySelector('#check-note').textContent));
  if (await note() !== 'Checking… new posts show as they arrive.') f.push('checking: ' + JSON.stringify(await note()));
  await p.evaluate(() => window.__readEnds('w1', null));
  await p.waitForFunction(() => document.querySelector('#check-note').textContent === 'Checked.', null, { timeout: 2000 })
    .catch(() => f.push('not "Checked." once the read ended: ' + 'got another note'));
  return f;
});
