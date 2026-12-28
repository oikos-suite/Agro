// Wanda's screens on this page exist in the light and the dark theme. Every <img data-shot="name">
// shows the one matching the page's theme, and swaps when the visitor flips it.
(() => {
  const root = document.documentElement;
  const show = () => {
    const theme = root.dataset.theme === 'night' ? 'dark' : 'light';
    document.querySelectorAll('img[data-shot]').forEach((img) => {
      img.src = `./assets/shots/wanda/${theme}/${img.dataset.shot}.webp`;
    });
  };
  show();
  new MutationObserver(show).observe(root, { attributes: true, attributeFilter: ['data-theme'] });
})();
