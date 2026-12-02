const { run } = require('./stub');
run('regress_S264_error_line_contrast', async (p) => {
  const f = [];
  await p.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
  await p.evaluate(() => { window.watane.call = () => Promise.reject({ code: 'x', message: 'blog-based follows github:<owner>/<repo>' }); });
  await p.fill('#address', 'nonsense');
  await p.click('#follow button');
  await p.waitForFunction(() => document.querySelector('#error').textContent !== '');
  await p.evaluate(() => { document.activeElement.blur(); scrollTo(0, 0); return document.fonts.ready; });
  const box = await p.$eval('#error', (e) => { const g = document.createRange(); g.selectNodeContents(e); const r = g.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, color: getComputedStyle(e).color }; });
  await p.addStyleTag({ content: '#error { color: transparent !important; }' });
  const png = (await p.screenshot({ clip: { x: box.x, y: box.y, width: box.w, height: box.h } })).toString('base64');
  const worst = await p.evaluate(async ({ png, color }) => {
    const img = new Image(); img.src = 'data:image/png;base64,' + png; await img.decode();
    const c = document.createElement('canvas'); c.width = img.width; c.height = img.height;
    const g = c.getContext('2d'); g.drawImage(img, 0, 0);
    g.fillStyle = color; const ink = g.fillStyle.match(/[0-9a-f]{2}/g).map((h) => parseInt(h, 16));
    const lum = (v) => { const [r, gg, b] = v.map((x) => { x /= 255; return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * gg + 0.0722 * b; };
    const d = g.getImageData(0, 0, c.width, c.height).data;
    let w = 99;
    for (let k = 0; k < d.length; k += 4) { const [a, b] = [lum(ink), lum([d[k], d[k + 1], d[k + 2]])].sort((m, n) => n - m); w = Math.min(w, (a + 0.05) / (b + 0.05)); }
    return w;
  }, { png, color: box.color });
  if (worst < 4.5) f.push('light: #error text ' + worst.toFixed(2) + ':1 on the page ground behind it');
  return f;
});
