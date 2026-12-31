// Settings schema, defaults and applying them before the page is drawn.
const FONTS = { system: 'System', inter: 'Inter', lora: 'Lora', merriweather: 'Merriweather', 'atkinson-hyperlegible': 'Atkinson (easy reading)',
  'jetbrains-mono': 'JetBrains Mono', 'fira-code': 'Fira Code', cairo: 'Cairo (Arabic)', 'noto-naskh-arabic': 'Naskh (Arabic)' };
const SCHEMA = {
  General: [
    ['lang', 'Language', 'select', { en: 'English', ar: 'العربية', fr: 'Français', es: 'Español' }],
    ['style', 'Theme', 'select', { minimal: 'Minimal', library: 'Library', wiki: 'Encyclopedia', notebook: 'Notebook', magazine: 'Magazine', terminal: 'Terminal', focus: 'Focus' }],
    ['color', 'Colors', 'select', { auto: 'Auto', light: 'Light', dark: 'Dark', black: 'Black', sepia: 'Sepia', ocean: 'Ocean', forest: 'Forest' }],
    ['accent', 'Accent color', 'color'],
    ['layout', 'Library layout', 'select', { grid: 'Grid', list: 'List' }],
    ['motion', 'Animations', 'checkbox'],
  ],
  Fonts: [
    ['textFont', 'Text font', 'select', { theme: 'Theme default', ...FONTS }],
    ['headFont', 'Heading font', 'select', { theme: 'Theme default', ...FONTS }],
    ['codeFont', 'Code font', 'select', { ...FONTS }],
  ],
  Reading: [
    ['size', 'Text size', 'range', 14, 30, 1],
    ['spacing', 'Line spacing', 'range', 1.4, 2.4, 0.1],
    ['gap', 'Paragraph spacing', 'range', 0.5, 2, 0.1],
    ['width', 'Page width', 'range', 30, 70, 2],
    ['align', 'Alignment', 'select', { start: 'Start', justify: 'Justified' }],
  ],
  'Text design': [
    ['weight', 'Font weight', 'select', { 400: 'Normal', 500: 'Medium', 700: 'Bold' }],
    ['word', 'Word spacing', 'range', 0, 0.6, 0.05],
    ['letter', 'Letter spacing', 'range', 0, 0.15, 0.01],
    ['indent', 'First line indent', 'range', 0, 3, 0.5],
    ['headScale', 'Heading size', 'range', 0.8, 1.5, 0.1],
    ['codeSize', 'Code size', 'range', 0.6, 1.2, 0.05],
    ['lines', 'Line guides', 'select', { none: 'None', ruled: 'Ruled', stripes: 'Stripes' }],
    ['custom', 'Use my text colors', 'checkbox'],
    ['ink', 'Text color', 'color'],
    ['paper', 'Background color', 'color'],
  ],
  Lessons: [
    ['header', 'Header in lessons', 'checkbox'],
    ['pager', 'Previous / next buttons', 'checkbox'],
    ['favorite', 'Favorite button', 'checkbox'],
    ['notes', 'My notes', 'checkbox'],
    ['toc', 'Table of contents', 'checkbox'],
    ['progress', 'Reading progress bar', 'checkbox'],
    ['wrap', 'Wrap long code lines', 'checkbox'],
    ['copy', 'Copy buttons', 'checkbox'],
    ['boxes', 'Highlight boxes', 'select', { tinted: 'Tinted', outline: 'Outline', plain: 'Plain' }],
  ],
};
const DEFAULTS = { lang: 'en', style: 'minimal', color: 'auto', accent: '#2747d9', layout: 'grid', motion: true, textFont: 'theme', headFont: 'theme',
  codeFont: 'jetbrains-mono', size: '18', spacing: '1.8', gap: '1', width: '46', align: 'start', toc: false, progress: false, wrap: false, copy: false, header: false, pager: false, favorite: false, notes: false, boxes: 'tinted',
  weight: '400', word: '0', letter: '0', indent: '0', headScale: '1', codeSize: '0.85', lines: 'none', custom: false, ink: '#17202e', paper: '#ffffff' };
let settings = { ...DEFAULTS };
try { Object.assign(settings, JSON.parse(localStorage.settings || '{}')); } catch {}
// learn-center.lua wins over the Settings page.
const LOCKED = window.CONFIG?.settings || {};
Object.assign(settings, LOCKED);

function addFont(name, url, weight = '400') {
  document.fonts.add(new FontFace(name, `url("${url}")`, { weight, display: 'swap' }));
}
for (const name of Object.keys(FONTS).slice(1)) for (const w of ['400', '700']) addFont(name, `/static/fonts/${name}-${w}.woff2`, w);

function apply() {
  const root = document.documentElement, s = settings, d = root.dataset;
  d.color = s.color === 'auto' ? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') : s.color;
  for (const k of ['style', 'layout', 'boxes']) d[k] = s[k];
  for (const k of ['motion', 'toc', 'progress', 'wrap', 'copy', 'header', 'pager', 'favorite', 'notes']) d[k] = s[k] ? 'on' : 'off';
  const set = (name, value) => value ? root.style.setProperty(name, value) : root.style.removeProperty(name);
  const font = f => f === 'theme' ? '' : f === 'system' ? 'system-ui, sans-serif' : `"${f}", "noto-naskh-arabic", sans-serif`;
  root.lang = s.lang;
  root.dir = s.lang === 'ar' ? 'rtl' : 'ltr';
  set('--link', s.accent === DEFAULTS.accent ? '' : s.accent);
  set('--user-font', font(s.textFont));
  set('--user-head', font(s.headFont));
  set('--code', font(s.codeFont));
  set('--size', s.size + 'px');
  set('--spacing', s.spacing);
  set('--gap', s.gap + 'em');
  set('--width', s.width + 'rem');
  set('--align', s.align);
  set('--weight', s.weight);
  set('--word', s.word + 'em');
  set('--letter', s.letter + 'em');
  set('--indent', s.indent + 'em');
  set('--head-scale', s.headScale);
  set('--code-size', s.codeSize + 'em');
  set('--ink', s.custom ? s.ink : '');
  set('--paper', s.custom ? s.paper : '');
  d.lines = s.lines;
}
apply();
document.head.append(Object.assign(document.createElement('style'), { textContent: window.CONFIG?.css || '' }));
