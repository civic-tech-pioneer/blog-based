// S305-3 (#51): opening another post or version fails while the editor holds unsaved edits: the
// edits, the heading and the version list stay on the post they were typed on, and a note says so.
const { run } = require('./stub');
run('regress_S305_failed_switch_keeps_edits', async (p) => {
  const f = [];
  const ed = () => p.evaluate(() => ({ heading: document.querySelector('#heading').textContent,
    version: document.querySelector('#versions').value, text: document.querySelector('#text').value,
    note: document.querySelector('#note').textContent, error: document.querySelector('#error').textContent }));
  // posts.read fails for the reads that `bad` matches (null: none fail).
  await p.evaluate(() => {
    const c = window.watane.call;
    window.__bad = null;
    window.watane.call = (fn, a) => (fn === 'posts.read' && window.__bad && window.__bad(a) ? Promise.reject({ code: 'x', message: 'read failed' }) : c(fn, a));
    window.__posts.p1.push('# T\n\ntwo\n'); window.__posts.p9 = ['# U\n']; window.__sendChanged();
  });
  await p.waitForFunction(() => document.querySelectorAll('#posts li').length === 2);
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  await p.fill('#text', 'EDIT');
  const failed = async () => {
    await p.waitForFunction(() => document.querySelector('#error').textContent !== '');
    const s = await ed();
    await p.evaluate(() => { document.querySelector('#error').textContent = ''; });
    return s;
  };

  // AC1: another post.
  await p.evaluate(() => { window.__bad = (a) => a.id === 'p9'; });
  await p.click('#posts li:nth-child(2) button');
  let s = await failed();
  if (s.text !== 'EDIT' || s.heading !== 'T' || s.version !== '2') f.push('another post: the editor left the edits: ' + JSON.stringify(s));
  if (!/unsaved edits are still here/.test(s.note)) f.push('another post: no note that the edits are kept: ' + JSON.stringify(s.note));
  if (!/read failed/.test(s.error)) f.push('another post: the alert line does not show the error');

  // AC2: another version of the same post.
  await p.evaluate(() => { document.querySelector('#note').textContent = ''; window.__bad = (a) => a.version === 1; });
  await p.selectOption('#versions', '1');
  s = await failed();
  if (s.text !== 'EDIT' || s.heading !== 'T' || s.version !== '2') f.push('another version: the editor left the edits: ' + JSON.stringify(s));
  if (!/unsaved edits are still here/.test(s.note)) f.push('another version: no note that the edits are kept: ' + JSON.stringify(s.note));

  // AC3: a newer version arrived meanwhile: the note still says so.
  await p.evaluate(() => window.__agentWrites('agent v3'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 3);
  await p.selectOption('#versions', '1');
  s = await failed();
  if (s.text !== 'EDIT' || s.version !== '2') f.push('past a newer version: the editor left the edits: ' + JSON.stringify(s));
  if (!/unsaved edits are still here/.test(s.note) || !/newer version \(v3\)/.test(s.note)) f.push('past a newer version: the note lost a part: ' + JSON.stringify(s.note));

  // AC4: no unsaved edits, a failed open adds no note.
  await p.evaluate(() => { window.__bad = null; });
  await p.click('#save');
  await p.waitForFunction(() => window.__writes.length === 1);
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 4);
  await p.evaluate(() => { window.__bad = (a) => a.id === 'p9'; });
  await p.click('#posts li:nth-child(2) button');
  s = await failed();
  if (s.note !== '' || s.heading !== 'EDIT') f.push('a clean failed open: ' + JSON.stringify(s));
  return f;
});
