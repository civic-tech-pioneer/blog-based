// S231 (#33, review S224 P1.7): a writer with no name yet (its name is its address, or empty) shows
// its address and no "calls themselves" claim; a real name still shows as the claim.
const { run } = require('./stub');
run('regress_S231_no_claim_without_name', async (p) => {
  const f = [];
  await p.evaluate(() => {
    window.__writers.push({ id: 'w1', address: 'github:a/b@main', name: 'github:a/b@main', posts: [], waiting: false, reading: false, error: null });
    window.__writers.push({ id: 'w2', address: 'github:c/d@main', name: '', posts: [], waiting: false, reading: false, error: null });
    window.__writers.push({ id: 'w3', address: 'github:e/f@main', name: 'Eve', posts: [], waiting: false, reading: false, error: null });
    window.__sendChanged();
  });
  await p.waitForFunction(() => document.querySelectorAll('#writers .writer').length === 3);
  const rows = await p.evaluate(() => [...document.querySelectorAll('#writers .writer')].map((li) => li.firstChild.textContent));
  if (rows[0] !== 'github:a/b@main') f.push('name = address: ' + JSON.stringify(rows[0]));
  if (rows[1] !== 'github:c/d@main') f.push('empty name: ' + JSON.stringify(rows[1]));
  if (rows[2] !== 'github:e/f@main calls themselves \u201cEve\u201d') f.push('a name: ' + JSON.stringify(rows[2]));
  if (await p.evaluate(() => document.querySelectorAll('#writers .claim').length) !== 1) f.push('claim elements');
  return f;
});
