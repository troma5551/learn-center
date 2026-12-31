// The quiet lesson view, keyboard and swipe control, and the config editor.
if (article) {
  document.body.classList.add('lesson');
  const links = () => ({
    next: document.querySelector('.pager a[data-t="Next"]'),
    prev: document.querySelector('.pager a[data-t="Previous"]'),
    edit: document.querySelector('nav .end'),
    back: document.querySelector('nav a:nth-child(2)'),
  });
  const menu = document.createElement('button');
  menu.id = 'menu';
  menu.textContent = '⋯';
  menu.setAttribute('aria-label', 'Menu');
  menu.onclick = () => document.body.classList.toggle('open');
  document.body.append(menu);
  const run = action => action === 'menu' ? menu.click() : links()[action]?.click();
  addEventListener('keydown', e => {
    const action = (window.CONFIG?.binds || {})[e.key];
    if (action && !e.ctrlKey && !e.metaKey && !e.altKey && !e.target.closest('input,textarea,select')) run(action);
  });
  let start;
  article.addEventListener('touchstart', e => {
    start = e.target.closest('pre,table,.math') ? null : e.touches[0];
  }, { passive: true });
  article.addEventListener('touchend', e => {
    if (!start) return;
    const x = e.changedTouches[0].clientX - start.clientX, y = e.changedTouches[0].clientY - start.clientY;
    if (Math.abs(x) > 90 && Math.abs(x) > Math.abs(y) * 2) run(x < 0 ? 'next' : 'prev');
  });
}
const code = document.getElementById('config');
if (code) {
  const status = document.getElementById('status');
  document.getElementById('apply').onclick = async () => {
    const response = await fetch('/api/config', { method: 'POST', headers: { 'X-Learn-Center': '1' }, body: code.value });
    if (response.ok) location.reload();
    else status.textContent = await response.text();
  };
}
