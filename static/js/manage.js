// Creating, editing, importing and deleting lessons.
async function send(action, params, body) {
  const response = await fetch(`/api/${action}?${new URLSearchParams(params)}`, { method: 'POST', headers: { 'X-Learn-Center': '1' }, body });
  const text = await response.text();
  if (!response.ok) { alert(text); throw new Error(text); }
  return text;
}
const editor = document.getElementById('editor');
const area = document.getElementById('text');
const subject = editor?.dataset.subject || document.querySelector('[data-subject]')?.dataset.subject;
let dirty = false;
if (area) {
  let timer;
  area.oninput = () => {
    dirty = true;
    // Update the preview shortly after typing stops.
    clearTimeout(timer);
    timer = setTimeout(() => draw().catch(() => {}), 700);
  };
  addEventListener('beforeunload', e => { if (dirty) e.preventDefault(); });
}
function insert(text) {
  area.setRangeText(text, area.selectionStart, area.selectionEnd, 'end');
  area.focus();
  area.oninput();
}
const SNIPPETS = {
  SVG: '\n```svg\n<svg viewBox="0 0 200 100">\n  <title>Circle</title>\n  <circle cx="100" cy="50" r="40" fill="#4f8cff"/>\n</svg>\n```\n',
  Table: '\n| Name | Value |\n|---|---|\n| a | 1 |\n',
  Code: '\n```c\n\n```\n', Math: '\n$$\nF = ma\n$$\n' };
let version = 0;
async function draw() {
  const current = ++version;
  const html = await send('preview', {}, area.value);
  if (current !== version) return; // a newer preview is on the way
  const view = document.getElementById('preview');
  view.innerHTML = html;
  enhance(view);
  translate(view);
}
const actions = {
  'new-subject': async () => {
    const name = prompt(t('New subject'));
    if (name?.trim()) location.href = await send('subject', { s: name.trim() });
  },
  'delete-subject': async () => { if (!confirm(`${t('Delete subject')}: ${subject}?`)) return; const url = await send('delete', { s: subject }); migrate(`/l/${encodeURIComponent(subject)}/`, null); location.href = url; },
  'delete-lesson': async () => {
    if (!confirm(`${t('Delete')}?`)) return;
    dirty = false;
    const url = await send('delete', { s: subject, n: editor.dataset.name });
    migrate(url + '/' + encodeURIComponent(editor.dataset.name), null);
    location.href = url;
  },
  save: async () => {
    const url = await send('save', { s: subject, n: editor.dataset.name }, area.value);
    dirty = false;
    location.href = url;
  },
  preview: async () => {
    await draw();
    document.getElementById('preview').scrollIntoView();
  },
};
document.querySelectorAll('[data-action]').forEach(b => b.onclick = () => actions[b.dataset.action]().catch(() => {}));
document.querySelectorAll('[data-insert]').forEach(b => b.onclick = () => {
  const kind = b.dataset.insert;
  insert(SNIPPETS[kind] || `\n> [!${kind.toUpperCase()}]\n> \n`);
});
document.getElementById('image')?.addEventListener('change', async e => {
  const file = e.target.files[0];
  if (file) insert(`\n![](${await send('image', { s: subject, n: file.name.replace(/\.xml$/i, '.svg') }, file)})\n`);
  e.target.value = '';
});
document.getElementById('import')?.addEventListener('change', async e => {
  for (const file of e.target.files) await send('save', { s: subject, n: file.name, new: '1' }, file);
  location.reload();
});
