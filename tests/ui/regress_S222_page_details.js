// S222-8 M1 to M7 (and #29): details of the publish and following sections.
const { run } = require('./stub');
run('regress_S222_page_details', async (p) => {
  const f = [];
  const txt = (sel) => p.evaluate((s) => document.querySelector(s).textContent, sel);
  const calls = (fn) => p.evaluate((n) => window.__calls.filter((c) => c.fn === n), fn);
  // M1: publish sends the shown version, not the latest.
  await p.evaluate(() => window.__agentWrites('agent v2'));
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  await p.selectOption('#versions', '1');
  await p.waitForFunction(() => document.querySelector('#publish-now').textContent === 'Publish v1');
  await p.click('#publish-now');
  await p.waitForFunction(() => window.__calls.some((c) => c.fn === 'publish.publish'));
  if (JSON.stringify((await calls('publish.publish'))[0].args) !== '{"id":"p1","version":1}') f.push('M1 publish args ' + JSON.stringify((await calls('publish.publish'))[0].args));
  // M2: the address is shown.
  await p.fill('#owner', 'alice'); await p.fill('#repo', 'blog'); await p.fill('#name', 'Alice');
  await p.click('#choose button');
  await p.waitForFunction(() => /address: https:\/\/x.test\//.test(document.querySelector('#backend').textContent));
  // M3: the downloaded bytes are the decoded archive bytes.
  await p.evaluate(() => { window.__archive = '\xff\x00\x80TAR'; });
  const [dl] = await Promise.all([p.waitForEvent('download'), p.click('#download')]);
  const got = Array.from(require('fs').readFileSync(await dl.path()));
  if (got.join(',') !== [255, 0, 128, 84, 65, 82].join(',')) f.push('M3 bytes ' + got.join(','));
  // M4 to M7 and #29.
  await p.evaluate(() => {
    window.__writers.push({ id: 'w1', address: 'github:bob/blog@main', name: 'Bob (github:eve/blog@main)',
      posts: [{ id: 'a1', title: 'Hello', version: 3 }], waiting: true, error: 'boom' });
    window.__sendChanged();
  });
  await p.waitForSelector('#writers .writer');
  const w = await txt('#writers');
  if (!/Hello \(latest v3\)/.test(w)) f.push('M4 latest v3: ' + w);
  if (!/Waiting for the first posts\./.test(w)) f.push('M5 waiting: ' + w);
  if (!/Error: boom/.test(w)) f.push('M6 error: ' + w);
  if (await txt('#writers .address') !== 'github:bob/blog@main') f.push('address element: ' + JSON.stringify(await txt('#writers .address')));
  if (await txt('#writers .claim') !== ' calls themselves “Bob (github:eve/blog@main)”') f.push('claim element: ' + JSON.stringify(await txt('#writers .claim')));
  if (await p.evaluate(() => document.querySelectorAll('#writers select option').length) !== 3) f.push('picker options');
  if (await p.evaluate(() => document.querySelector('#writers select').value) !== '3') f.push('picker not on latest');
  await p.selectOption('#writers select', '2');
  await p.click('#writers li li button');
  await p.waitForFunction(() => !document.querySelector('#followed-text').hidden);
  const r = (await calls('following.read'))[0];
  if (JSON.stringify(r.args) !== '{"writer":"w1","id":"a1","version":2}') f.push('M7 read args ' + JSON.stringify(r.args));
  return f;
});
