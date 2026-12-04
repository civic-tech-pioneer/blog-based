// S334-5 (#54, S305 P1.3): Undo whose read fails. The editor stays where it is, the alert line shows
// the error, and the offer stays so a later Undo still brings the set-aside edits back; edits typed
// since are kept and the note says so (#51, as for a failed switch).
const { run } = require('./stub');
run('regress_S334_failed_undo', async (p) => {
  const f = [];
  const ed = () => p.evaluate(() => ({ heading: document.querySelector('#heading').textContent,
    version: document.querySelector('#versions').value, text: document.querySelector('#text').value,
    readOnly: document.querySelector('#text').readOnly, note: document.querySelector('#note').textContent,
    error: document.querySelector('#error').textContent,
    undo: document.querySelector('#undo-note').hidden ? null : document.querySelector('#undo-note').textContent }));
  // Click Undo only while the offer shows, so a missing offer is named instead of timing out.
  const undo = async (when) => {
    if ((await ed()).undo !== null) { await p.click('#undo'); return true; }
    f.push('no Undo offer ' + when); return false;
  };
  // posts.read of p1 fails while window.__bad is set.
  await p.evaluate(() => {
    const c = window.watane.call;
    window.__bad = false;
    window.watane.call = (fn, a) => (fn === 'posts.read' && window.__bad && a.id === 'p1' ? Promise.reject({ code: 'x', message: 'read failed' }) : c(fn, a));
    window.__posts.p1.push('# T\n\ntwo\n'); window.__posts.p9 = ['# U\n']; window.__sendChanged();
  });
  await p.waitForFunction(() => document.querySelectorAll('#posts li').length === 2);
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  await p.fill('#text', 'EDIT ONE');
  await p.click('#posts li:nth-child(2) button');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'U');
  if ((await ed()).undo === null) f.push('no Undo offer after leaving the edits');

  // AC2: the read fails: nothing moves, the error shows, the offer stays.
  await p.evaluate(() => { window.__bad = true; });
  if (!await undo('before the failed Undo')) return f;
  await p.waitForFunction(() => document.querySelector('#error').textContent !== '');
  let s = await ed();
  if (s.heading !== 'U' || s.text !== '# U\n' || s.readOnly) f.push('a failed Undo moved the editor: ' + JSON.stringify(s));
  if (!/read failed/.test(s.error)) f.push('a failed Undo does not show its error: ' + JSON.stringify(s.error));
  if (!s.undo || !s.undo.includes('“T”')) f.push('a failed Undo ended the offer: ' + JSON.stringify(s.undo));
  if (s.note !== '') f.push('a clean editor got a note: ' + JSON.stringify(s.note));

  // AC3: new edits typed, then a failed Undo: they stay, and the note says so.
  await p.evaluate(() => { document.querySelector('#error').textContent = ''; });
  await p.fill('#text', 'EDIT ON U');
  if (!await undo('before the failed Undo over new edits')) return f;
  await p.waitForFunction(() => document.querySelector('#error').textContent !== '');
  s = await ed();
  if (s.heading !== 'U' || s.text !== 'EDIT ON U' || s.readOnly) f.push('a failed Undo lost the new edits: ' + JSON.stringify(s));
  if (!/unsaved edits are still here/.test(s.note)) f.push('no note that the new edits are kept: ' + JSON.stringify(s.note));
  if (!s.undo || !s.undo.includes('“T”')) f.push('the offer for “T” ended: ' + JSON.stringify(s.undo));

  // The read works again: Undo brings the first edits back on p1 v2, and offers the ones on U.
  await p.evaluate(() => { window.__bad = false; document.querySelector('#error').textContent = ''; });
  if (!await undo('before the later Undo')) return f;
  await p.waitForFunction(() => document.querySelector('#text').value === 'EDIT ONE');
  s = await ed();
  if (s.heading !== 'T' || s.version !== '2' || s.readOnly) f.push('the later Undo did not reopen p1 v2 editable: ' + JSON.stringify(s));
  if (!s.undo || !s.undo.includes('“U”')) f.push('the edits on U are not offered back: ' + JSON.stringify(s.undo));
  return f;
});
