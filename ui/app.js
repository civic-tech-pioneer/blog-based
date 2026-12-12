const $ = (id) => document.getElementById(id);
const alertLine = $('error');
const textBox = $('text');
const versions = $('versions');
const from = $('from');
const to = $('to');

// id: open post (null for a new one); latest: its newest version; viewing: version shown;
// editing: the text box is editable (a new post, or the version shown was the latest when loaded;
// it stays so when another writer saves, so unsaved edits can still be saved as the next version);
// base: the text last loaded or saved, to tell unsaved edits from none; title: the shown version's title.
let showingNewest = false; // the note says "Showing v<n>, the newest." and the text still equals the loaded text
// The note belongs to this page's awaited check, never to durable writer state.
let checking = false;
let checkFailed = []; // the writers of this check whose refresh the host rejected or answered err
const state = { id: null, title: '', latest: 0, viewing: null, editing: true, base: '' };

const fail = (error) => { alertLine.textContent = safeError((error && error.message) || String(error)); };
const clear = () => { alertLine.textContent = ''; };
// Calls a function; resolves with the value, shows an err reply or a rejection in the alert line and resolves null.
const call = (fn, args, onError) => watane.call(fn, args === undefined ? null : args).then((reply) => {
  if (reply && typeof reply === 'object' && 'err' in reply) { const message = String(reply.err); fail({ message }); if (onError) onError(message); return null; }
  if (reply && typeof reply === 'object' && 'ok' in reply) return reply.ok;
  return reply;
}, (error) => { fail(error); if (onError) onError((error && error.message) || String(error)); return null; });

const readOnly = () => !state.editing;
const dirty = () => !readOnly() && textBox.value !== state.base;

// Leaving unsaved edits asks nothing (F-LOOK-4): `go` switches the editor and resolves true when it
// did; the edits left behind are set aside, and the editor offers Undo. `consumed`: the set-aside
// edits that `go` puts back, whose offer ends unless newer edits were left now.
let aside = null; // { id, title, version, text }: the unsaved text and the post and version it was typed on
function leave(go, consumed) {
  const kept = dirty() ? { id: state.id, title: state.title, version: state.viewing, text: textBox.value } : null;
  return Promise.resolve(go()).then((done) => {
    if (!done) { if (kept) keptAfterFailure(); return; }
    if (kept) offerUndo(kept);
    else if (consumed) offerUndo(null);
  });
}
// The switch failed (its error is in the alert line): the editor still holds the edits (#51).
function keptAfterFailure() {
  const newer = state.viewing !== state.latest ? ' A newer version (v' + state.latest + ') exists; saving makes a new version after it.' : '';
  $('note').textContent = 'That did not open; your unsaved edits are still here.' + newer;
}
function offerUndo(edits) {
  aside = edits;
  $('undo-note').hidden = !edits;
  $('undo-text').textContent = !edits ? '' : edits.id === null
    ? 'Your unsaved new post was set aside.'
    : 'Your unsaved edits to \u201c' + edits.title + '\u201d were set aside.';
}
// Puts set-aside edits back, unsaved, on the post and version they were typed on.
function restore(edits) {
  if (edits.id === null) { newPost(); textBox.value = edits.text; return true; }
  return openPost(edits.id, edits.version).then((done) => {
    if (!done) return false;
    textBox.value = edits.text;
    if (readOnly()) { // a newer version came meanwhile: the edits stay savable after it, as in changed()
      state.editing = true;
      renderEditor();
      $('note').textContent = 'A newer version (v' + state.latest + ') exists. Your edits are kept; saving makes a new version after it.';
    }
    return true;
  });
}

function fillSelect(select, count, selected) {
  select.replaceChildren();
  for (let n = 1; n <= count; n++) {
    const option = document.createElement('option');
    option.value = String(n);
    option.textContent = 'v' + n;
    select.appendChild(option);
  }
  if (selected) select.value = String(selected);
  select.disabled = count === 0;
}

function renderEditor() {
  const open = state.id !== null;
  // The person's words: the title; the id and version go behind Technical details (Drift; #50).
  $('heading').textContent = open ? state.title : 'New post';
  $('post-details').hidden = !open;
  $('post-id').textContent = open ? state.id : '';
  $('post-version').textContent = open ? 'v' + state.viewing : '';
  fillSelect(versions, state.latest, state.viewing);
  // Compare's "to" follows the newest when the version count changes; with an equal count it keeps its pick.
  const f = from.value, t = to.value, same = to.options.length === state.latest;
  fillSelect(from, state.latest, f && Number(f) <= state.latest ? f : 1);
  fillSelect(to, state.latest, same && t ? t : state.latest);
  $('compare').disabled = state.latest < 1;
  textBox.readOnly = readOnly();
  $('save').disabled = readOnly();
  $('publish-now').disabled = !open;
  $('publish-now').textContent = open ? 'Publish v' + state.viewing : 'Publish';
}

function load(post) {
  state.id = post.id;
  state.title = post.title;
  state.latest = post.latest;
  state.viewing = post.version;
  state.editing = post.version === post.latest;
  state.base = post.text;
  showingNewest = false;
  textBox.value = post.text;
  $('note').textContent = readOnly() ? 'Version v' + post.version + ' is read-only; the latest is v' + post.latest + '.' : '';
  renderEditor();
}

function renderList(list) {
  const ul = $('posts');
  ul.replaceChildren();
  $('empty').hidden = list.length > 0;
  for (const item of list) {
    const li = document.createElement('li');
    const button = document.createElement('button');
    button.type = 'button';
    const title = document.createElement('span');
    title.textContent = item.title;
    const v = document.createElement('span');
    v.className = 'v';
    v.textContent = 'v' + item.version;
    button.append(title, v);
    if (item.id === state.id) button.setAttribute('aria-current', 'true');
    button.addEventListener('click', () => leave(() => openPost(item.id, null)));
    li.appendChild(button);
    ul.appendChild(li);
  }
}

const refreshList = () => call('posts.list').then((list) => { if (list) renderList(list); });

function openPost(id, version) {
  return call('posts.read', { id, version }).then((post) => {
    if (!post) return false;
    clear();
    $('diff').replaceChildren();
    load(post);
    refreshList();
    return true;
  });
}

function newPost() {
  state.id = null; state.title = ''; state.latest = 0; state.viewing = null; state.editing = true; state.base = '';
  showingNewest = false;
  textBox.value = '';
  $('note').textContent = '';
  $('diff').replaceChildren();
  clear();
  renderEditor();
  refreshList();
}

function save() {
  const id = state.id;
  return call('posts.write', { id, text: textBox.value }).then((summary) => {
    if (!summary) return;
    clear();
    offerUndo(null);
    return openPost(summary.id, null);
  });
}

function compare() {
  if (state.id === null) return;
  call('posts.diff', { id: state.id, from: Number(from.value), to: Number(to.value) }).then((lines) => {
    if (!lines) return;
    clear();
    const box = $('diff');
    box.replaceChildren();
    for (const line of lines) {
      const row = document.createElement('div');
      row.className = line.change;
      row.textContent = (line.change === 'added' ? '+ ' : line.change === 'removed' ? '- ' : '  ') + line.text;
      box.appendChild(row);
    }
    if (lines.length === 0) box.textContent = 'No lines.';
  });
}

// A change from elsewhere (the agent, another tab): refresh the list, and the open post unless it holds unsaved edits.
function changed() {
  refreshList();
  if (state.id === null) return;
  call('posts.read', { id: state.id, version: null }).then((post) => {
    if (!post || post.id !== state.id) return;
    if (post.latest === state.latest) return;
    if (dirty()) {
      state.latest = post.latest;
      renderEditor();
      $('note').textContent = 'A newer version (v' + post.latest + ') exists. Your edits are kept; saving makes a new version after it.';
    } else if (!readOnly()) {
      load(post);
    } else {
      state.latest = post.latest;
      renderEditor();
      $('note').textContent = 'A newer version (v' + post.latest + ') exists.';
    }
  });
}

versions.addEventListener('change', () => {
  const n = Number(versions.value);
  leave(() => openPost(state.id, n)).then(() => { versions.value = String(state.viewing); });
});
$('new').addEventListener('click', () => leave(() => { newPost(); return true; }));
$('undo').addEventListener('click', () => { const edits = aside; if (edits) leave(() => restore(edits), edits); });
$('save').addEventListener('click', save);
// Edits undone back to the loaded text while a newer version exists: nothing holds the editor on the
// old version any more, so show the newest.
textBox.addEventListener('input', () => {
  if (showingNewest && textBox.value !== state.base) { showingNewest = false; $('note').textContent = ''; }
  if (state.id !== null && !readOnly() && !dirty() && state.viewing !== state.latest) {
    openPost(state.id, null).then(() => {
      if (state.viewing === state.latest) { showingNewest = true; $('note').textContent = 'Showing v' + state.latest + ', the newest.'; }
    });
  }
});
$('compare').addEventListener('click', compare);

// Publish (TECHNICAL 5.10).
function renderBackend(current) {
  let text = 'No backend yet';
  const b = current && current.backend;
  if (b && b.github) text = 'GitHub: ' + b.github.owner + '/' + b.github.repo + ' (' + b.github.branch + ')';
  else if (b && 'channel' in b) text = 'Channel' + (b.channel ? ': ' + b.channel : '');
  if (current && current.name) text += '; name: ' + current.name;
  if (current && current.address) text += '; address: ' + current.address;
  $('backend').textContent = text;
}
const readBackend = () => call('publish.current').then((current) => { if (current) renderBackend(current); });

$('choose').addEventListener('submit', (event) => {
  event.preventDefault();
  const backend = { github: { owner: $('owner').value, repo: $('repo').value, branch: $('branch').value } };
  call('publish.choose', { backend, name: $('name').value }).then((settings) => { if (settings) { clear(); readBackend(); } });
});
$('publish-now').addEventListener('click', () => {
  if (state.id === null || state.viewing === null) return;
  const version = state.viewing;
  call('publish.publish', { id: state.id, version }).then((summary) => {
    if (!summary) return;
    clear();
    $('publish-note').textContent = 'Published v' + version + ' of post ' + state.id + '.';
    readBackend();
  });
});
$('site').addEventListener('click', () => {
  call('publish.site').then((site) => {
    if (!site) return;
    clear();
    const steps = $('steps');
    steps.textContent = site.steps.join('\n');
    steps.hidden = false;
    $('site-summary').textContent = site.files + ' files, ' + site['archive-bytes'] + ' bytes, SHA-256 ' + site['archive-sha256'];
  });
});
$('download').addEventListener('click', () => {
  call('publish.archive').then((archive) => {
    if (!archive) return;
    clear();
    const raw = atob(String(archive).replace(/^blog-based-archive:/, ''));
    const bytes = new Uint8Array(raw.length);
    for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
    const url = URL.createObjectURL(new Blob([bytes], { type: 'application/x-tar' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'blog-based-site.tar';
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  });
});

// Following.
function showFollowed(reply) {
  $('followed-heading').hidden = false;
  $('followed-heading').textContent = reply.post.title + ' (v' + reply.post.version + ' of ' + reply.post.latest + ')';
  $('followed-text').hidden = false;
  $('followed-text').textContent = reply.post.text;
  $('followed-note').textContent = reply.changed ? 'This version changed at the writer; you see the text as first kept.' : '';
}

function renderWriters(list) {
  const ul = $('writers');
  ul.replaceChildren();
  $('no-writers').hidden = list.length > 0;
  for (const writer of list) {
    const li = document.createElement('li');
    li.className = 'writer';
    // The address is the writer's identity; the name is only her claim, in its own element.
    const head = document.createElement('div');
    const address = document.createElement('code');
    address.className = 'address';
    address.textContent = writer.address;
    head.appendChild(address);
    // Until the first read the name is the address: no claim then (#33).
    if (writer.name && writer.name !== writer.address) {
      const claim = document.createElement('span');
      claim.className = 'claim';
      claim.textContent = ' calls themselves \u201c' + writer.name + '\u201d';
      head.appendChild(claim);
    }
    li.appendChild(head);
    if (writer.waiting) {
      const w = document.createElement('div');
      w.textContent = 'Waiting for the first posts.';
      li.appendChild(w);
    }
    if (writer.error) {
      const e = document.createElement('div');
      e.textContent = 'Error: ' + safeError(writer.error);
      li.appendChild(e);
    }
    const posts = document.createElement('ul');
    for (const post of writer.posts) {
      const item = document.createElement('li');
      const label = document.createElement('span');
      label.textContent = post.title + ' (latest v' + post.version + ') ';
      const pick = document.createElement('select');
      pick.setAttribute('aria-label', 'Version of ' + post.title);
      fillSelect(pick, post.version, post.version);
      const open = document.createElement('button');
      open.type = 'button';
      open.textContent = 'Read';
      open.addEventListener('click', () => {
        call('following.read', { writer: writer.id, id: post.id, version: Number(pick.value) }).then((reply) => { if (reply) { clear(); showFollowed(reply); } });
      });
      item.append(label, pick, open);
      posts.appendChild(item);
    }
    li.appendChild(posts);
    ul.appendChild(li);
  }
}
const safeError = (error) => {
  const clean = Array.from(String(error)).filter((c) => !/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u.test(c));
  return clean.length > 300 ? clean.slice(0, 299).join('') + '…' : clean.join('');
};
// Named by the address, never the claimed name (#29); most errors already start with it.
const byAddress = (writer, error) => {
  const message = safeError(error);
  return safeError(message.startsWith(writer.address) ? message : writer.address + ': ' + message);
};

const readWriters = () => {
  return call('following.writers').then((list) => {
    if (!list) return;
    renderWriters(list);
    return list;
  });
};

$('follow').addEventListener('submit', (event) => {
  event.preventDefault();
  call('following.follow', { address: $('address').value }).then((writer) => {
    if (!writer) return;
    clear();
    $('address').value = '';
    readWriters();
  });
});
$('check').addEventListener('click', async () => {
  if (checking) return;
  checking = true;
  const note = $('check-note');
  const list = await call('following.writers');
  if (!list) { checking = false; return; }
  if (list.length === 0) { note.textContent = 'No writers to check.'; checking = false; return; }
  renderWriters(list);
  note.textContent = 'Checking… new posts show as they arrive.';
  checkFailed = [];
  for (const writer of list) {
    await call('following.refresh', { writer: writer.id }, (message) => checkFailed.push(byAddress(writer, message)));
    await readWriters();
  }
  const done = await readWriters() || [];
  const problems = done.filter((w) => w.error).map((w) => byAddress(w, w.error)).concat(checkFailed);
  const shown = problems.slice(0, 3);
  const more = problems.length > shown.length ? '; and ' + (problems.length - shown.length) + ' more' : '';
  note.textContent = problems.length ? 'Could not check: ' + shown.join('; ') + more : 'Checked.';
  checking = false;
});

watane.on((message) => { if (message.type === 'changed') { changed(); readBackend(); readWriters(); } });
newPost();
