// S213 F1.1: unsaved edits stay editable and savable after another writer saves a newer version.
// F-AGENT-3: an agent saves while the page holds edits: the page keeps them and says a newer version exists.
const { run } = require('./stub');
run('regress_S213_stale_edits_locked', async (p) => {
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#text').value === '# T\n\none\n');
  await p.fill('#text', 'PERSON EDIT');
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  const s = await p.evaluate(() => ({ text: document.querySelector('#text').value,
    readOnly: document.querySelector('#text').readOnly, saveDisabled: document.querySelector('#save').disabled,
    note: document.querySelector('#note').textContent }));
  const failures = [];
  if (s.text !== 'PERSON EDIT') failures.push('edits lost: ' + JSON.stringify(s.text)); // F-AGENT-3
  if (!/A newer version \(v2\) exists/.test(s.note)) failures.push('no note that a newer version exists: ' + JSON.stringify(s.note)); // F-AGENT-3
  if (s.readOnly) failures.push('textarea is read-only after another writer saved');
  if (s.saveDisabled) failures.push('Save is disabled after another writer saved');
  if (!s.saveDisabled) {
    await p.click('#save'); await p.waitForTimeout(300);
    const w = await p.evaluate(() => ({ writes: window.__writes, n: window.__posts.p1.length }));
    if (w.n !== 3 || w.writes[0] !== 'PERSON EDIT') failures.push('Save did not make v3 with the person text: ' + JSON.stringify(w));
  }
  return failures;
});
