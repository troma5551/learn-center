// Builds the settings controls from SCHEMA.
function control([key, label, type, a, b, c]) {
  const wrap = document.createElement('label');
  const text = document.createElement('span');
  text.textContent = label;
  text.dataset.t = label;
  const input = document.createElement(type === 'select' ? 'select' : 'input');
  if (type === 'select') for (const [value, name] of Object.entries(a)) input.add(new Option(name, value));
  else input.type = type;
  if (type === 'range') Object.assign(input, { min: a, max: b, step: c });
  input.dataset.set = key;
  if (type === 'checkbox') input.checked = settings[key]; else input.value = settings[key];
  input.oninput = () => { settings[key] = type === 'checkbox' ? input.checked : input.value; save(); };
  if (key in LOCKED) { input.disabled = true; wrap.title = 'Set in learn-center.lua'; wrap.classList.add('locked'); }
  wrap.append(text, input);
  return wrap;
}
function save() {
  try { localStorage.settings = JSON.stringify(settings); } catch {}
  Object.assign(settings, LOCKED);
  apply();
  translate(document);
}
function button(text, action) {
  const b = document.createElement('button');
  b.textContent = text;
  b.dataset.t = text;
  b.onclick = action;
  return b;
}
function build(panel) {
  const kind = panel.dataset.panel;
  panel.textContent = '';
  for (const [title, fields] of Object.entries(SCHEMA)) {
    const shown = fields.filter(f => kind === 'all' || (kind === 'home' ? ['style', 'color'] : ['size', 'spacing', 'gap', 'width', 'align', 'textFont', 'color', ...SCHEMA['Text design'].map(x => x[0])]).includes(f[0]));
    if (!shown.length) continue;
    const group = document.createElement(kind === 'all' ? 'fieldset' : 'div');
    group.className = 'toolbar';
    if (kind === 'all') { const l = document.createElement('legend'); l.textContent = title; l.dataset.t = title; group.append(l); }
    group.append(...shown.map(control));
    panel.append(group);
    translate(panel);
  }
  if (kind !== 'all') return;
  const box = document.createElement('textarea');
  box.rows = 4;
  box.placeholder = 'Settings backup';
  panel.append(box,
    button('Export', () => { box.value = JSON.stringify(settings); box.select(); }),
    button('Import', () => {
      try { Object.assign(settings, JSON.parse(box.value)); save(); build(panel); }
      catch { alert('This is not a valid settings backup.'); }
    }),
    button('Reset all', () => { if (confirm('Reset all settings?')) { settings = { ...DEFAULTS }; save(); build(panel); } }));
}
const panels = document.querySelectorAll('[data-panel]');
panels.forEach(build);
fetch('/fonts').then(r => r.text()).then(list => {
  list.split('\n').filter(Boolean).forEach(file => {
    const name = file.replace(/\.\w+$/, '');
    addFont(name, '/static/fonts/custom/' + encodeURIComponent(file));
    for (const f of Object.values(SCHEMA).flat()) if (/Font$/.test(f[0])) f[3][name] = name;
  });
  apply();
  panels.forEach(build);
}).catch(() => {});
const aa = document.getElementById('aa'), reader = document.getElementById('reader');
aa.hidden = !article;
aa.onclick = () => { build(reader); reader.hidden = !reader.hidden; };
translate(document);
