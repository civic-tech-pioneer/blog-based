// S231 (#33, review S224 P1.6): "Checking…" stays while any writer still reads, even across
// `changed`; when every read fails the note says "Could not check: …" by address; reads that all
// fail before any `changed` arrives still end the note.
const { run } = require('./stub');
run('regress_S231_check_until_reads_end', async (p) => {
  const f = [];
  const note = () => p.evaluate(() => document.querySelector('#check-note').textContent);
  const settle = () => p.waitForTimeout(200);
  await p.evaluate(() => {
    for (const [id, a] of [['w1', 'github:a/b@main'], ['w2', 'github:c/d@main']]) {
      window.__writers.push({ id, address: a, name: '', posts: [], waiting: false, reading: false, error: null });
    }
    window.__refreshes = [{ kept: 0, remaining: 1, error: null }, { kept: 0, remaining: 1, error: null }];
  });
  await p.click('#check');
  await p.waitForFunction(() => /Checking/.test(document.querySelector('#check-note').textContent));
  await p.evaluate(() => window.__readEnds('w1', null));
  await settle();
  if (await note() !== 'Checking… new posts show as they arrive.') f.push('cleared while w2 reads: ' + JSON.stringify(await note()));
  await p.evaluate(() => window.__readEnds('w2', 'github:c/d@main: the read failed: TLS'));
  await p.waitForFunction(() => /Could not/.test(document.querySelector('#check-note').textContent), null, { timeout: 2000 }).catch(() => {});
  if (await note() !== 'Could not check: github:c/d@main: the read failed: TLS') f.push('one failed: ' + JSON.stringify(await note()));
  // Every read fails at once: the reads end before the page has a `changed` to wait for.
  await p.evaluate(() => {
    const orig = window.watane.call;
    window.watane.call = (fn, args) => {
      if (fn !== 'following.refresh') return orig(fn, args);
      const w = window.__writers.find((x) => x.id === args.writer);
      w.error = w.address + ': the read failed: TLS';
      return Promise.resolve({ ok: { kept: 0, remaining: 0, error: null } });
    };
  });
  await p.click('#check');
  await p.waitForFunction(() => /Could not/.test(document.querySelector('#check-note').textContent), null, { timeout: 2000 }).catch(() => {});
  const want = 'Could not check: github:a/b@main: the read failed: TLS; github:c/d@main: the read failed: TLS';
  if (await note() !== want) f.push('all failed: ' + JSON.stringify(await note()));
  return f;
});
