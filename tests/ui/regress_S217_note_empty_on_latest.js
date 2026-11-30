// #10: opening a post, a clean refresh on `changed`, and Save leave no note on the latest version.
const { run } = require('./stub');
const note = (p) => p.evaluate(() => document.querySelector('#note').textContent);
run('regress_S217_note_empty_on_latest', async (p) => {
  const failures = [];
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#text').value === '# T\n\none\n');
  if (await note(p) !== '') failures.push('open: note ' + JSON.stringify(await note(p)));
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  if (await note(p) !== '') failures.push('clean refresh: note ' + JSON.stringify(await note(p)));
  await p.fill('#text', 'mine');
  await p.click('#save');
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 3);
  if (await note(p) !== '') failures.push('save: note ' + JSON.stringify(await note(p)));
  return failures;
});
