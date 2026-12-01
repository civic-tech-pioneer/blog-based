const { run } = require('./stub');
run('regress_S231_refresh_rejected_is_not_checked', async (p) => {
  const f = [];
  const note = () => p.evaluate(() => document.querySelector('#check-note').textContent);
  await p.evaluate(() => {
    window.__writers.push({ id: 'w1', address: 'github:a/b@main', name: 'github:a/b@main', posts: [], waiting: false, reading: false, error: null });
    const orig = window.watane.call;
    window.watane.call = (fn, args) => (fn === 'following.refresh' ? Promise.reject({ code: 'trap', message: 'the call failed' }) : orig(fn, args));
  });
  await p.click('#check');
  await p.waitForTimeout(300);
  if (!/^Could not check/.test(await note())) f.push('every refresh failed, the note says ' + JSON.stringify(await note()));
  return f;
});
