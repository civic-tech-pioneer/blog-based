// F-FOLLOW-4, F-FOLLOW-8: show settled writers and bound errors from old state or rejected calls.
const { run } = require('./stub');
run('regress_S461_page_safety', async (p) => {
  const failures = [];
  await p.evaluate(() => {
    window.__writers = [
      { id: 'w1', address: 'github:a/one@main', name: 'One', posts: [], waiting: false, error: null },
      { id: 'w2', address: 'github:b/two@main', name: 'Two', posts: [], waiting: false, error: null },
    ];
    window.__refreshes = [
      { kept: 1, remaining: 0, error: null, addPost: { id: 'p1', title: 'New post', version: 1 } },
      { kept: 0, remaining: 1, error: null },
    ];
    window.__sendChanged();
  });
  await p.click('#check');
  await p.waitForFunction(() => window.__pendingRefreshes.w2);
  if (!(await p.locator('#writers').textContent()).includes('New post')) failures.push('first writer was not rendered while second read waited');
  await p.evaluate(() => window.__readEnds('w2', null));
  await p.waitForFunction(() => document.querySelector('#check-note').textContent === 'Checked.');

  await p.evaluate(() => {
    window.__rejectWriterReadAt = window.__writersReadCount + 2;
    window.__refreshes = [{ kept: 0, remaining: 0, error: null }, { kept: 0, remaining: 0, error: null }];
  });
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent === 'Checked.');
  await p.click('#check');
  await p.waitForFunction(() => window.__calls.filter((c) => c.fn === 'following.refresh').length >= 6);
  await p.waitForFunction(() => document.querySelector('#check-note').textContent === 'Checked.');

  await p.evaluate(() => {
    window.__writers[0].error = 'x'.repeat(500) + '\u202e\n';
    window.__sendChanged();
  });
  await p.waitForFunction(() => document.querySelector('#writers .writer').textContent.includes('Error:'));
  const oldError = await p.locator('#writers .writer').first().textContent();
  if (oldError.includes('\u202e') || oldError.includes('x'.repeat(301))) failures.push('old writer error was not filtered and capped');
  await p.evaluate(() => {
    window.__writers[0].error = null;
    window.__refreshes = [{ reject: 'z'.repeat(500) + '\u202e\n' }, { kept: 0, remaining: 0, error: null }];
  });
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent.startsWith('Could not check:'));
  const note = await p.locator('#check-note').textContent();
  if (note.includes('\u202e') || note.includes('\n') || note.includes('z'.repeat(301)) || note.length > 318) failures.push('refresh rejection was not filtered and capped');
  const alert = await p.locator('#error').textContent();
  if (alert.includes('\u202e') || alert.includes('\n') || alert.includes('z'.repeat(301))) failures.push('refresh rejection escaped into the alert line');
  await p.evaluate(() => {
    window.__writers[0].error = 'a'.repeat(500);
    window.__writers[1].error = 'second writer failed';
  });
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent.includes('github:b/two@main'));
  if (!(await p.locator('#check-note').textContent()).includes('second writer failed')) failures.push('first long error hid the second writer');
  // AC2 (#73 P2.5, F-FOLLOW-8): four errors show three details and one remainder.
  await p.evaluate(() => {
    window.__writers = Array.from({ length: 4 }, (_, i) => ({
      id: 'limit' + i, address: 'github:limit/' + i + '@main', name: 'Limit ' + i,
      posts: [], waiting: false, error: 'failure ' + i,
    }));
    window.__refreshes = Array.from({ length: 4 }, () => ({ kept: 0, remaining: 0, error: null }));
    window.__sendChanged();
  });
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent.startsWith('Could not check:'));
  const limited = await p.locator('#check-note').textContent();
  if (!limited.includes('failure 0') || !limited.includes('failure 1') || !limited.includes('failure 2') ||
      limited.includes('failure 3') || !limited.endsWith('; and 1 more')) {
    failures.push('four errors did not show three details and a remainder: ' + JSON.stringify(limited));
  }
  // AC1 (#83 P1.3, F-FOLLOW-8): a second remainder count catches a fixed "; and 1 more".
  await p.evaluate(() => {
    window.__writers = Array.from({ length: 5 }, (_, i) => ({
      id: 'five' + i, address: 'github:five/' + i + '@main', name: 'Five ' + i,
      posts: [], waiting: false, error: 'five failure ' + i,
    }));
    window.__refreshes = Array.from({ length: 5 }, () => ({ kept: 0, remaining: 0, error: null }));
    window.__sendChanged();
  });
  await p.click('#check');
  await p.waitForFunction(() => document.querySelector('#check-note').textContent.startsWith('Could not check:'));
  const five = await p.locator('#check-note').textContent();
  if (!five.includes('five failure 0') || !five.includes('five failure 1') || !five.includes('five failure 2') ||
      five.includes('five failure 3') || five.includes('five failure 4') || !five.endsWith('; and 2 more')) {
    failures.push('five errors did not show three details and two more: ' + JSON.stringify(five));
  }
  return failures;
});
