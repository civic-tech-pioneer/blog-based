// A followed title and text containing markup shows literally and runs nothing.
const { run } = require('./stub');
run('regress_S222_followed_text_is_text', async (p) => {
  const f = [];
  await p.fill('#address', 'https://alice.test/');
  await p.click('#follow button');
  await p.waitForSelector('#writers .writer');
  await p.click('#writers li li button');
  await p.waitForFunction(() => !document.querySelector('#followed-text').hidden);
  const s = await p.evaluate(() => ({ list: document.querySelector('#writers').textContent, head: document.querySelector('#followed-heading').textContent,
    body: document.querySelector('#followed-text').textContent, imgs: document.querySelectorAll('#writers img, #followed-heading img, #followed-text b, #followed-text img').length, pwned: window.__pwned }));
  if (!s.list.includes('<img src=x onerror=')) f.push('list title not literal');
  if (!s.head.includes('<img src=x onerror=')) f.push('heading not literal');
  if (s.body !== '<b>body</b>') f.push('body not literal');
  if (s.imgs || s.pwned) f.push('markup became elements or ran');
  return f;
});
