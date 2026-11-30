// #4: after an agent saves v2 and the person undoes her edits back to v1's text, the page shows v2.
const { run } = require('./stub');
const V1 = '# T\n\none\n';
run('regress_S215_undo_follows_latest', async (p) => {
  const failures = [];
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction((v1) => document.querySelector('#text').value === v1, V1);
  await p.fill('#text', 'PERSON EDIT');
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  const kept = await p.evaluate(() => document.querySelector('#note').textContent);
  if (!/kept/.test(kept)) failures.push('with edits, the note does not say they are kept: ' + JSON.stringify(kept));
  // #9: typing more while a newer version exists keeps the edits and the version (the !dirty() guard).
  await p.fill('#text', 'PERSON EDIT 2');
  await p.waitForTimeout(300);
  const more = await p.evaluate(() => ({ text: document.querySelector('#text').value, version: document.querySelector('#versions').value }));
  if (more.text !== 'PERSON EDIT 2' || more.version !== '1') failures.push('typing more with a newer version lost the edits: ' + JSON.stringify(more));
  await p.fill('#text', V1);
  await p.waitForTimeout(300);
  const s = await p.evaluate(() => ({ text: document.querySelector('#text').value,
    version: document.querySelector('#versions').value, readOnly: document.querySelector('#text').readOnly,
    note: document.querySelector('#note').textContent }));
  if (s.text !== 'agent v2') failures.push('editor did not move to v2: text ' + JSON.stringify(s.text));
  if (s.version !== '2') failures.push('version picker not on v2: ' + s.version);
  if (s.readOnly) failures.push('v2 is read-only');
  if (s.note !== 'Showing v2, the newest.') failures.push('note does not say which version she sees: ' + JSON.stringify(s.note));
  return failures;
});
