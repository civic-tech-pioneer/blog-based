const $ = (id) => document.getElementById(id);
const alertLine = $('error');
const textBox = $('text');
const versions = $('versions');
const from = $('from');
const to = $('to');

// id: open post (null for a new one); latest: its newest version; viewing: version shown;
// editing: the text box is editable (a new post, or the version shown was the latest when loaded;
// it stays so when another writer saves, so unsaved edits can still be saved as the next version);
// base: the text last loaded or saved, to tell unsaved edits from none.
const state = { id: null, latest: 0, viewing: null, editing: true, base: '' };

const fail = (error) => { alertLine.textContent = (error && error.message) || String(error); };
const clear = () => { alertLine.textContent = ''; };
// Calls a function; resolves with the value, shows an err reply or a rejection in the alert line and resolves null.
const call = (fn, args) => watane.call(fn, args === undefined ? null : args).then((reply) => {
  if (reply && typeof reply === 'object' && 'err' in reply) { fail({ message: String(reply.err) }); return null; }
  if (reply && typeof reply === 'object' && 'ok' in reply) return reply.ok;
  return reply;
}, (error) => { fail(error); return null; });

const readOnly = () => !state.editing;
const dirty = () => !readOnly() && textBox.value !== state.base;
// True when nothing unsaved would be lost, or the person agrees to discard it.
const mayLeave = () => !dirty() || window.confirm('Discard your unsaved edits?');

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
  $('heading').textContent = open ? 'Post ' + state.id : 'New post';
  fillSelect(versions, state.latest, state.viewing);
  // Compare's "to" follows the newest when the version count changes; with an equal count it keeps its pick.
  const f = from.value, t = to.value, same = to.options.length === state.latest;
  fillSelect(from, state.latest, f && Number(f) <= state.latest ? f : 1);
  fillSelect(to, state.latest, same && t ? t : state.latest);
  $('compare').disabled = state.latest < 1;
  textBox.readOnly = readOnly();
  $('save').disabled = readOnly();
}

function load(post) {
  state.id = post.id;
  state.latest = post.latest;
  state.viewing = post.version;
  state.editing = post.version === post.latest;
  state.base = post.text;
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
    button.addEventListener('click', () => { if (mayLeave()) openPost(item.id, null); });
    li.appendChild(button);
    ul.appendChild(li);
  }
}

const refreshList = () => call('posts.list').then((list) => { if (list) renderList(list); });

function openPost(id, version) {
  return call('posts.read', { id, version }).then((post) => {
    if (!post) return;
    clear();
    $('diff').replaceChildren();
    load(post);
    refreshList();
  });
}

function newPost() {
  state.id = null; state.latest = 0; state.viewing = null; state.editing = true; state.base = '';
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
  if (!mayLeave()) { versions.value = String(state.viewing); return; }
  openPost(state.id, n);
});
$('new').addEventListener('click', () => { if (mayLeave()) newPost(); });
$('save').addEventListener('click', save);
// Edits undone back to the loaded text while a newer version exists: nothing holds the editor on the
// old version any more, so show the newest.
textBox.addEventListener('input', () => {
  if (state.id !== null && !readOnly() && !dirty() && state.viewing !== state.latest) {
    openPost(state.id, null).then(() => {
      if (state.viewing === state.latest) $('note').textContent = 'Showing v' + state.latest + ', the newest.';
    });
  }
});
$('compare').addEventListener('click', compare);
watane.on((message) => { if (message.type === 'changed') changed(); });
newPost();
