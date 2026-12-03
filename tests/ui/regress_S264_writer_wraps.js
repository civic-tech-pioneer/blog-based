// The review's pin for S264 P1.2 (#41 r2 P2.2): a long writer address wraps inside .writer at 360 px.
const { run } = require('./stub');
run('regress_S264_writer_wraps', async (p) => {
  await p.setViewportSize({ width: 360, height: 800 });
  await p.evaluate(() => { window.__writers.push({ id: 'w1', address: 'github:' + 'b'.repeat(80) + '/blog@main', name: 'B'.repeat(80), posts: [], waiting: false, error: null }); });
  await p.click('#check').catch(() => {});
  await p.waitForSelector('.writer');
  const [sw, cw] = await p.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
  return sw > cw ? ['a long writer address widens the page: ' + sw + ' > ' + cw] : [];
});
