// #5: after any new version (the person's own Save or an agent's), Compare's "to" is the newest.
const { run } = require('./stub');
const pair = (p) => p.evaluate(() => document.querySelector('#from').value + '->' + document.querySelector('#to').value);
run('regress_S215_compare_to_newest', async (p) => {
  const failures = [];
  await p.fill('#text', '# New\n\na\n');
  await p.click('#save');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'New');
  await p.fill('#text', '# New\n\nb\n');
  await p.click('#save');
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  let got = await pair(p);
  if (got !== '1->2') failures.push('after the second Save, Compare is ' + got + ', not 1->2');
  // An agent's version, editor clean.
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  // F-AGENT-2: each version an agent saves shows on the open page, with no reload.
  await p.evaluate(() => { window.__sameLoad = true; });
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  await p.evaluate(() => window.__agentWrites('agent v3'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 3);
  if (await p.evaluate(() => document.querySelector('#text').value) !== 'agent v3') failures.push('the agent\'s v3 is not shown'); // F-AGENT-2
  if (!(await p.evaluate(() => window.__sameLoad))) failures.push('the page reloaded'); // F-AGENT-2
  got = await pair(p);
  if (got !== '1->3') failures.push('after the agent saved v3, Compare is ' + got + ', not 1->3');
  // A "to" the person picked stays while no version arrives.
  await p.selectOption('#to', '2');
  await p.click('#compare');
  await p.click('#posts li:nth-child(1) button');
  await p.waitForTimeout(200);
  got = await pair(p);
  if (got !== '1->2') failures.push('a picked "to" did not stay on reopening the post: ' + got);
  return failures;
});
