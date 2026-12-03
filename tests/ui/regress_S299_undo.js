// S299 (#40, F-LOOK-4): leaving unsaved edits asks nothing; the editor offers Undo, which puts the
// text back, unsaved, on the post and version it was typed on.
const { run } = require('./stub');
run('regress_S299_undo', async (p) => {
  const f = [];
  const dialogs = [];
  p.on('dialog', (d) => { dialogs.push(d.message()); d.dismiss(); });
  const ed = () => p.evaluate(() => ({
    heading: document.querySelector('#heading').textContent, version: document.querySelector('#versions').value,
    text: document.querySelector('#text').value, readOnly: document.querySelector('#text').readOnly,
    note: document.querySelector('#undo-note').hidden ? null : document.querySelector('#undo-note').textContent }));
  const open = async (n) => { await p.click('#posts li:nth-child(' + n + ') button'); };
  await p.evaluate(() => { window.__posts.p1.push('# T\n\ntwo\n'); window.__posts.p9 = ['# U\n']; window.__sendChanged(); });
  await p.waitForFunction(() => document.querySelectorAll('#posts li').length === 2);

  // AC4: leaving with no unsaved edits offers nothing.
  await open(1);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  await open(2);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'U');
  if ((await ed()).note !== null) f.push('a clean leave offers undo');

  // AC1, AC2, AC3: another post.
  await open(1);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  // #50: the id and the version shown sit behind Technical details, not in the heading.
  const tech = await p.evaluate(() => ({ hidden: document.querySelector('#post-details').hidden,
    summary: document.querySelector('#post-details summary').textContent, text: document.querySelector('#post-details p').textContent }));
  if (tech.hidden || tech.summary !== 'Technical details' || !/p1/.test(tech.text) || !/v2/.test(tech.text)) f.push('no Technical details with p1 v2: ' + JSON.stringify(tech));
  await p.fill('#text', 'EDIT ONE');
  await open(2);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'U');
  let s = await ed();
  // #50: the note names the post by its title; the id and version stay behind Technical details.
  if (!s.note || !s.note.includes('\u201cT\u201d') || /\bp\d|\bv\d/.test(s.note)) f.push('another post: the undo note does not name \u201cT\u201d alone: ' + JSON.stringify(s.note));
  if (!(await p.$('#undo-note button#undo'))) f.push('no Undo button in the note');
  else if ((await p.textContent('#undo')).trim() !== 'Undo') f.push('the button does not say Undo');
  await p.click('#undo');
  await p.waitForFunction(() => document.querySelector('#text').value === 'EDIT ONE');
  s = await ed();
  if (s.heading !== 'T' || s.version !== '2' || s.readOnly) f.push('undo did not reopen p1 v2 editable: ' + JSON.stringify(s));
  if (s.note !== null) f.push('the undo note stays after Undo');

  // Still unsaved: AC3 Save makes it the next version. First: choosing another version.
  await p.selectOption('#versions', '1');
  await p.waitForFunction(() => document.querySelector('#text').value === '# T\n\none\n');
  s = await ed();
  if (!s.note || !s.note.includes('\u201cT\u201d')) f.push('another version: no undo note: ' + JSON.stringify(s.note));
  await p.click('#undo');
  await p.waitForFunction(() => document.querySelector('#text').value === 'EDIT ONE');
  s = await ed();
  if (s.version !== '2' || s.readOnly) f.push('undo after a version change is not on v2, editable: ' + JSON.stringify(s));

  // New post.
  await p.click('#new');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'New post');
  s = await ed();
  if (s.text !== '' || !s.note) f.push('new post: not switched with an undo note: ' + JSON.stringify(s));
  await p.click('#undo');
  await p.waitForFunction(() => document.querySelector('#text').value === 'EDIT ONE');

  // Unsaved text of a new post comes back to a new post.
  await p.click('#new');
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'New post');
  await p.fill('#text', 'DRAFT');
  await open(2);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'U');
  s = await ed();
  if (!s.note || !/new post/i.test(s.note)) f.push('new post left: no undo note naming it: ' + JSON.stringify(s.note));
  await p.click('#undo');
  await p.waitForFunction(() => document.querySelector('#text').value === 'DRAFT');
  s = await ed();
  if (s.heading !== 'New post' || s.readOnly) f.push('undo did not return to New post: ' + JSON.stringify(s));
  if (!(await p.evaluate(() => document.querySelector('#post-details').hidden))) f.push('Technical details shown for a new post');

  // AC4: a save ends the offer; AC3: the restored text saves as a new version.
  await open(1);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  await p.click('#undo');
  await p.waitForFunction(() => document.querySelector('#text').value === 'DRAFT');
  await p.click('#save');
  await p.waitForFunction(() => window.__writes.length === 1);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'DRAFT');
  if ((await ed()).note !== null) f.push('the undo note stays after Save');

  // AC4 (#47): a Save ends an offer that is still open: edits set aside on p1, then p9 saved.
  await open(1);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  await p.fill('#text', 'EDIT X');
  await open(2);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'U');
  if ((await ed()).note === null) f.push('no undo offer before the Save');
  await p.fill('#text', '# U\n\nY\n');
  await p.click('#save');
  await p.waitForFunction(() => window.__writes.length === 2);
  await p.waitForFunction(() => document.querySelectorAll('#versions option').length === 2);
  if ((await ed()).note !== null) f.push('an open undo offer stays after Save');

  // A newer version saved elsewhere while the edits were set aside: undo keeps them savable after it.
  await open(1);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'T');
  await p.fill('#text', 'EDIT TWO');
  await open(2);
  await p.waitForFunction(() => document.querySelector('#heading').textContent === 'U');
  await p.evaluate(() => window.__agentWrites('agent v3'));
  await p.click('#undo');
  await p.waitForFunction(() => document.querySelector('#text').value === 'EDIT TWO');
  s = await ed();
  if (s.heading !== 'T' || s.version !== '2' || s.readOnly) f.push('undo past a newer version is not p1 v2, editable: ' + JSON.stringify(s));
  await p.click('#save');
  await p.waitForFunction(() => window.__writes.length === 3);
  const n = await p.evaluate(() => [window.__posts.p1.length, window.__posts.p1[3]]);
  if (n[0] !== 4 || n[1] !== 'EDIT TWO') f.push('save after undo did not make v4: ' + JSON.stringify(n));

  if (dialogs.length) f.push('a question was asked: ' + dialogs.join(' | '));
  return f;
});
