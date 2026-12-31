// Favorites, personal notes, export and import, renaming and reordering.
const load = key => { try { return JSON.parse(localStorage[key] || '{}'); } catch { return {}; } };
const store = (key, value) => { try { localStorage[key] = JSON.stringify(value); } catch { alert('Browser storage is full or blocked.'); } };

/** Moves (or removes, when `to` is null) saved favorites and notes. */
function migrate(from, to, pairs) {
  for (const key of ['favorites', 'notes']) {
    const out = {};
    for (const [path, value] of Object.entries(load(key))) {
      let next = path;
      if (pairs) next = pairs.get(path) || path;
      else if (path === from || (from.endsWith('/') && path.startsWith(from))) next = to && to + path.slice(from.length);
      if (next) out[next] = value;
    }
    store(key, out);
  }
}
function make(tag, text, props = {}) {
  const el = Object.assign(document.createElement(tag), props);
  if (text) { el.textContent = t(text); el.dataset.t = text; }
  return el;
}

// Lesson page: favorite button and notes.
if (article) {
  const path = location.pathname;
  const star = make('button');
  const draw = () => star.textContent = (load('favorites')[path] ? '★ ' : '☆ ') + t('Favorite');
  star.onclick = () => {
    const all = load('favorites');
    if (all[path]) delete all[path];
    else all[path] = article.querySelector('h1')?.textContent || document.title;
    store('favorites', all);
    draw();
  };
  draw();
  const notes = make('textarea', '', { rows: 5, dir: 'auto', value: load('notes')[path] || '' });
  notes.oninput = () => {
    const all = load('notes');
    if (notes.value) all[path] = notes.value; else delete all[path];
    store('notes', all);
  };
  article.after(star, make('h3', 'My notes'), notes);
}

// Home page: list of favorites.
const favorites = document.getElementById('favorites');
if (favorites) {
  const items = Object.entries(load('favorites'));
  if (items.length) favorites.append(make('h2', 'Favorites'), ...items.map(([href, name]) =>
    Object.assign(document.createElement('a'), { className: 'card', href, textContent: '★ ' + name, dir: 'auto' })));
}

// Subject page: reorder, rename and export.
const base = subject && `/l/${encodeURIComponent(subject)}/`;
document.querySelectorAll('.contents li').forEach(li => {
  const link = li.querySelector('a');
  const file = decodeURIComponent(link.getAttribute('href').split('/').pop());
  const move = async to => {
    const out = await send('move', { s: subject, n: file, to });
    migrate(null, null, new Map(out.split('\n').map(l => l.split('\t').map(n => base + n))));
    location.reload();
  };
  const small = (label, hint, action) => {
    const b = document.createElement('button');
    Object.assign(b, { className: 'small', textContent: label, title: t(hint), onclick: action });
    b.setAttribute('aria-label', t(hint));
    return b;
  };
  li.append(small('↑', 'Move up', () => move('up')), small('↓', 'Move down', () => move('down')), small('✎', 'Rename', async () => {
    const name = prompt(t('Rename'), link.textContent)?.trim();
    if (name) { await send('rename-lesson', { s: subject, n: file, to: name }); location.reload(); }
  }));
});
document.getElementById('rename')?.addEventListener('click', async () => {
  const to = prompt(t('Rename subject'), subject)?.trim();
  if (!to || to === subject) return;
  const url = await send('rename-subject', { s: subject, to });
  migrate(base, `/l/${encodeURIComponent(to)}/`);
  location.href = url;
});

const toBase64 = blob => new Promise(done => {
  const reader = new FileReader();
  reader.onload = () => done(reader.result.split(',')[1]);
  reader.readAsDataURL(blob);
});
document.getElementById('export')?.addEventListener('click', async () => {
  const s = encodeURIComponent(subject);
  const names = (await (await fetch(`/files/${s}`)).text()).split('\n').filter(Boolean);
  const pack = { format: 'learn-center', subject, files: [] };
  for (const name of names) {
    const image = name.startsWith('images/');
    const url = image ? `/l/${s}/images/${encodeURIComponent(name.slice(7))}` : `/raw/${s}/${encodeURIComponent(name)}`;
    const response = await fetch(url);
    if (!response.ok) return alert(`Could not export ${name}`);
    pack.files.push({ name, data: await toBase64(await response.blob()) });
  }
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([JSON.stringify(pack)], { type: 'application/json' }));
  a.download = `${subject}.learn.json`;
  a.click();
});
document.getElementById('import-pack')?.addEventListener('change', async e => {
  let pack;
  try { pack = JSON.parse(await e.target.files[0].text()); } catch {}
  if (pack?.format !== 'learn-center' || !Array.isArray(pack.files)) return alert('This is not a learn-Center subject file.');
  const name = prompt(t('Import subject'), pack.subject)?.trim();
  if (!name) return;
  const url = await send('subject', { s: name });
  for (const file of pack.files) {
    const bytes = Uint8Array.from(atob(file.data), c => c.charCodeAt(0));
    if (file.name.startsWith('images/')) await send('image', { s: name, n: file.name.slice(7) }, bytes);
    else await send('save', { s: name, n: file.name, new: '1' }, bytes);
  }
  location.href = url;
});
