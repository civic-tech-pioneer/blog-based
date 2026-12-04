// S334-4 (#56): the page wears the house style in the theme the system asks for (F-LOOK-1), and holds
// still and solid when the system asks for reduced motion and reduced transparency (F-LOOK-3).
const fs = require('fs');
const path = require('path');
const { run } = require('./stub');
const ui = process.argv[2] || path.join(__dirname, '..', '..', 'ui');
// Drift's tokens for each theme, as ui/drift.css declares them.
const css = fs.readFileSync(path.join(ui, 'drift.css'), 'utf8');
const dark = (css.match(/@media \(prefers-color-scheme: dark\) \{\s*:root \{([^}]*)\}/) || [])[1] || '';
// The light tokens: the first rule that starts a line with `:root {`, outside comments.
const light = (css.replace(/\/\*[\s\S]*?\*\//g, '').match(/^:root \{([^}]*)\}/m) || [])[1] || '';
const token = (block, name) => ((block.match(new RegExp('--' + name + ':\\s*([^;]+);')) || [])[1] || '').trim();
const rgb = (hex) => 'rgb(' + [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(', ') + ')';

run('regress_S334_theme_and_stillness', async (p) => {
  const f = [];
  await p.click('#posts li:nth-child(1) button');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  const look = () => p.evaluate(() => {
    const cs = (e) => getComputedStyle(e);
    return { bg: cs(document.documentElement).backgroundColor, ink: cs(document.body).color,
      card: cs(document.querySelector('.card')).borderRadius, scheme: cs(document.documentElement).colorScheme,
      surface: cs(document.querySelector('#new')).backgroundColor };
  });
  const seen = {};
  for (const [theme, block] of [['light', light], ['dark', dark]]) {
    await p.emulateMedia({ colorScheme: theme });
    await p.waitForTimeout(400); // the buttons' colour transitions end
    const got = await look();
    seen[theme] = got;
    const want = { bg: rgb(token(block, 'bg')), ink: rgb(token(block, 'ink')), surface: rgb(token(block, 'surface')) };
    // F-LOOK-1: the page is Drift's, in the theme that the system setting asks for.
    for (const k of Object.keys(want)) if (got[k] !== want[k]) f.push(theme + ': ' + k + ' is ' + got[k] + ', not Drift\'s ' + want[k]); // F-LOOK-1
    if (got.scheme !== theme) f.push(theme + ': color-scheme is ' + got.scheme); // F-LOOK-1
    if (got.card !== token(light, 'r')) f.push(theme + ': a card is not Drift\'s card: radius ' + got.card); // F-LOOK-1
  }
  if (seen.light.bg === seen.dark.bg || seen.light.ink === seen.dark.ink) f.push('light and dark look the same'); // F-LOOK-1

  // F-LOOK-3, motion: the aurora drifts only when the system does not ask for reduced motion.
  // An animation runs on its own; a transition only follows a change (a press, a theme switch).
  const moving = () => p.evaluate(() => ({ running: document.getAnimations().filter((a) => a.playState === 'running' && !(a instanceof CSSTransition)).length,
    aurora: getComputedStyle(document.body, '::before').animationName }));
  await p.emulateMedia({ reducedMotion: 'no-preference' });
  const free = await moving();
  if (free.aurora === 'none') f.push('the aurora does not drift without reduced motion: the check below would prove nothing');
  await p.emulateMedia({ reducedMotion: 'reduce' });
  await p.waitForTimeout(100);
  const still = await moving();
  if (still.running !== 0 || still.aurora !== 'none') f.push('reduced motion: something moves on its own: ' + JSON.stringify(still)); // F-LOOK-3

  // F-LOOK-3, transparency: every surface (a background that is not fully clear) is opaque, with no
  // backdrop filter. Playwright has no option for this media feature; the DevTools protocol does.
  const surfaces = () => p.evaluate(() => {
    const cv = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    const alpha = (c) => { cv.clearRect(0, 0, 1, 1); cv.fillStyle = '#000'; cv.fillStyle = c; cv.fillRect(0, 0, 1, 1); return cv.getImageData(0, 0, 1, 1).data[3] / 255; };
    const out = [];
    for (const e of document.querySelectorAll('body *')) {
      if (!e.getClientRects().length) continue;
      const s = getComputedStyle(e);
      const a = alpha(s.backgroundColor);
      const filter = s.backdropFilter || s.webkitBackdropFilter || 'none';
      if ((a > 0 && a < 1) || filter !== 'none') out.push((e.id ? '#' + e.id : e.tagName.toLowerCase() + '.' + e.className) + ' ' + s.backgroundColor + ' ' + filter);
    }
    return out;
  });
  const cdp = await p.context().newCDPSession(p);
  const transparency = (value) => cdp.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-transparency', value }] });
  await transparency('no-preference');
  if ((await surfaces()).length === 0) f.push('no translucent surface without reduced transparency: the check below would prove nothing');
  for (const theme of ['light', 'dark']) {
    await p.emulateMedia({ colorScheme: theme });
    await transparency('reduce');
    const clear = await surfaces();
    if (clear.length) f.push('reduced transparency, ' + theme + ': surfaces not solid: ' + clear.join('; ')); // F-LOOK-3
  }
  return f;
});
