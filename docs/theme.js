// Light or dark: the visitor's pick if they made one, otherwise the system's. Runs in <head> so
// the page never flashes the wrong scheme; the toggle button is wired once the DOM is ready.
(() => {
  const KEY = 'agro-theme';
  const root = document.documentElement;
  const system = window.matchMedia('(prefers-color-scheme: dark)');
  const apply = (theme) => { root.dataset.theme = theme; };
  const saved = localStorage.getItem(KEY);
  apply(saved || (system.matches ? 'dark' : 'light'));
  system.addEventListener('change', (e) => { if (!localStorage.getItem(KEY)) apply(e.matches ? 'dark' : 'light'); });

  document.addEventListener('DOMContentLoaded', () => {
    const button = document.getElementById('theme-toggle');
    if (!button) return;
    const icon = button.querySelector('.material-symbols-rounded');
    const sync = () => { icon.textContent = root.dataset.theme === 'dark' ? 'light_mode' : 'dark_mode'; };
    sync();
    button.addEventListener('click', () => {
      const next = root.dataset.theme === 'dark' ? 'light' : 'dark';
      localStorage.setItem(KEY, next);
      apply(next);
      sync();
    });
  });
})();
