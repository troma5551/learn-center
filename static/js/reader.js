// Turns rendered Markdown into boxes, code blocks, math and a table of contents.
function enhance(article) {
// An svg (or xml) code block that holds <svg> is drawn as a picture.
// It is shown through <img>, so scripts inside it never run.
article.querySelectorAll('pre code.language-svg, pre code.language-xml').forEach(code => {
  let svg = code.textContent.trim().replace(/^<\?xml[^>]*>\s*/, '');
  if (!svg.startsWith('<svg')) return;
  if (!svg.includes('xmlns=')) svg = svg.replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg"');
  const picture = document.createElement('img');
  picture.alt = svg.match(/<title>([^<]*)<\/title>/)?.[1] || 'Drawing';
  picture.className = 'drawing';
  picture.onerror = () => picture.replaceWith(Object.assign(document.createElement('p'), { textContent: 'This SVG has an error.' }));
  picture.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  code.parentElement.replaceWith(picture);
});
article.querySelectorAll('blockquote').forEach(box => {
  const p = box.querySelector('p'), first = p && p.firstChild;
  const m = first && first.nodeType === 3 && first.textContent.match(/^\[!(LAW|NOTE|IMPORTANT|EXAMPLE|WARNING)\]\s*/i);
  if (!m) return;
  const kind = m[1].toLowerCase();
  first.textContent = first.textContent.slice(m[0].length);
  if (!p.textContent.trim() && !p.querySelector('.math, img')) p.remove();
  box.className = 'box ' + kind;
  const label = document.createElement('strong');
  label.className = 'label';
  label.dataset.t = kind[0].toUpperCase() + kind.slice(1);
  label.textContent = kind[0].toUpperCase() + kind.slice(1);
  box.prepend(label);
});

const heads = article.querySelectorAll('h2,h3');
if (heads.length > 1) {
  const toc = document.createElement('details'), title = document.createElement('summary');
  toc.className = 'toc';
  toc.open = true;
  title.dataset.t = 'Contents';
  title.textContent = 'Contents';
  toc.append(title);
  heads.forEach((h, i) => {
    h.id = 's' + i;
    const a = document.createElement('a');
    a.href = '#s' + i;
    a.className = h.tagName.toLowerCase();
    a.textContent = h.textContent;
    a.dir = 'auto';
    toc.append(a);
  });
  (article.querySelector('h1') || { after: x => article.prepend(x) }).after(toc);
}

article.querySelectorAll('h1,h2,h3,h4,h5,h6,p,li,ul,ol,table,blockquote').forEach(el => {
  const text = el.cloneNode(true);
  text.querySelectorAll('pre,code,.math,.label').forEach(x => x.remove());
  el.dir = /[\u0590-\u08FF]/.test(text.textContent) ? 'rtl' : 'ltr';
});

if (window.katex) article.querySelectorAll('.math').forEach(el =>
  katex.render(el.textContent, el, { displayMode: el.classList.contains('math-display'), throwOnError: false }));

article.querySelectorAll('pre').forEach(pre => {
  const code = pre.querySelector('code'), raw = code.textContent;
  const lang = (code.className.match(/language-(\S+)/) || [])[1] || 'code';
  const wrap = document.createElement('div'), bar = document.createElement('div');
  const name = document.createElement('span'), button = document.createElement('button');
  wrap.className = 'codebox';
  wrap.dir = 'ltr';
  name.textContent = lang;
  button.textContent = 'Copy';
  button.onclick = async () => {
    try { await navigator.clipboard.writeText(raw); } catch { getSelection().selectAllChildren(code); return; }
    button.textContent = 'Copied';
    setTimeout(() => button.textContent = 'Copy', 1500);
  };
  bar.append(name, button);
  pre.replaceWith(wrap);
  wrap.append(bar, pre);
});
if (window.hljs) article.querySelectorAll('pre code').forEach(c => hljs.highlightElement(c));
}
const article = document.querySelector('article:not(#preview)');
if (article) enhance(article);
const bar = document.getElementById('progress');
if (article) addEventListener('scroll', () => {
  const max = document.documentElement.scrollHeight - innerHeight;
  bar.style.width = (max > 0 ? scrollY / max * 100 : 0) + '%';
}, { passive: true });
