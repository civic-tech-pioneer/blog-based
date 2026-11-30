// #5: after any new version (the person's own Save or an agent's), Compare's "to" is the newest.
const { run } = require('./stub');
const pair = (p) => p.evaluate(() => document.querySelector('#from').value + '->' + document.querySelector('#to').value);
run('regress_S215_compare_to_newest', async (p) => {
  const failures = [];
  await p.fill('#text', '# New\n\na\n');
  await p.click('#save');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'Post p2');
  await p.fill('#text', '# New\n\nb\n');
  await p.click('#save');
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  let got = await pair(p);
  if (got !== '1->2') failures.push('after the second Save, Compare is ' + got + ', not 1->2');
  // An agent's version, editor clean.
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'Post p1');
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  await p.evaluate(() => window.__agentWrites('agent v3'));
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 3);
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
