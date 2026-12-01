const { run } = require('./stub');
run('regress_S231_check_waits_past_a_channel_writer', async (p) => {
  const f = [];
  const note = () => p.evaluate(() => document.querySelector('#check-note').textContent);
  const ch = 'watane:yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy@https://a.example/#blog-based-posts';
  const later = 'following a watane channel comes in a later version of blog-based';
  await p.evaluate(([ch, later]) => {
    window.__writers.push({ id: 'w1', address: 'github:a/b@main', name: 'github:a/b@main', posts: [], waiting: false, reading: false, error: null });
    window.__writers.push({ id: 'w2', address: ch, name: ch, posts: [], waiting: true, reading: false, error: null });
    window.__refreshes = [{ kept: 0, remaining: 0, error: null }, { kept: 0, remaining: 0, error: later }];
  }, [ch, later]);
  await p.click('#check');
  await p.waitForTimeout(300);
  if (!/^Checking/.test(await note())) f.push('while github:a/b@main still reads: ' + JSON.stringify(await note()));
  await p.evaluate(() => window.__readEnds('w1', 'github:a/b@main: the read failed: TLS'));
  await p.waitForTimeout(300);
  const want = 'Could not check: github:a/b@main: the read failed: TLS; ' + ch + ': ' + later;
  if (await note() !== want) f.push('after the last read: ' + JSON.stringify(await note()));
  return f;
});
