// The site's three themes, as on the dashboard: cream, the planet's colour, and night. The
// visitor's pick if they made one, otherwise the system's between cream and night. Runs in <head>
// so the page never flashes the wrong one; the button is wired once the DOM is ready.
(() => {
  const KEY = 'agro-theme';
  const THEMES = ['cream', 'colour', 'night'];
  const LABELS = { cream: 'Cream', colour: 'Planet colour', night: 'Night' };
  // What this site kept before it had three themes.
  const RENAMED = { light: 'cream', dark: 'night' };
  const root = document.documentElement;
  const system = window.matchMedia('(prefers-color-scheme: dark)');

  function kept() {
    // Storage can be blocked (private windows, strict settings): the system's choice then stands.
    try {
      const theme = localStorage.getItem(KEY);
      return THEMES.includes(theme) ? theme : RENAMED[theme];
    } catch {
      return undefined;
    }
  }
  function keep(theme) {
    try {
      localStorage.setItem(KEY, theme);
    } catch {
      // Not kept: the theme lasts as long as the page does.
    }
  }

  let picked = kept();
  const wear = () => { root.dataset.theme = picked || (system.matches ? 'night' : 'cream'); };
  wear();

  document.addEventListener('DOMContentLoaded', () => {
    const button = document.getElementById('theme-button');
    const drawing = button.querySelector('use');
    const next = () => THEMES[(THEMES.indexOf(root.dataset.theme) + 1) % THEMES.length];
    const show = () => {
      const theme = root.dataset.theme;
      drawing.setAttribute('href', drawing.getAttribute('href').replace(/#.*/, `#theme-${theme}`));
      button.title = LABELS[theme];
      button.setAttribute('aria-label', `Theme: ${LABELS[theme]}. Switch to ${LABELS[next()]}.`);
    };
    show();
    system.addEventListener('change', () => { wear(); show(); });
    button.addEventListener('click', () => {
      picked = next();
      keep(picked);
      wear();
      show();
      button.classList.add('turned');
    });
    button.addEventListener('animationend', () => button.classList.remove('turned'));
  });
})();
