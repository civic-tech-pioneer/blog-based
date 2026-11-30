// #14 P1.2: "Showing v<n>, the newest." goes away on the next input that makes the text differ from the loaded text.
const { run } = require('./stub');
const note = (p) => p.evaluate(() => document.querySelector('#note').textContent);
run('regress_S224_showing_note_clears', async (p) => {
  const f = [];
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#text').value === '# T\n\none\n');
  await p.fill('#text', 'PERSON EDIT');
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  await p.fill('#text', '# T\n\none\n');
  await p.waitForFunction(() => /Showing v2/.test(document.querySelector('#note').textContent));
  await p.fill('#text', 'agent v2');
  await p.waitForTimeout(200);
  if (!/Showing v2/.test(await note(p))) f.push('note cleared while the text equals the loaded text: ' + JSON.stringify(await note(p)));
  await p.fill('#text', 'agent v2 more');
  if (await note(p) !== '') f.push('note stays after typing: ' + JSON.stringify(await note(p)));
  return f;
});
