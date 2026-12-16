// Builds the "See it in action" wall: columns of real Wanda screens, every other column drifting
// the other way, each at its own pace. The screens follow the page's theme, light or dark, and
// swap when the visitor flips it. Hovering the wall or pressing pause stops the drift.
(() => {
  const wall = document.getElementById('wall');
  if (!wall) return;
  const SCREENS = ['home', 'album', 'player', 'lyrics', 'library', 'search', 'home-playing'];
  const ALT = {
    home: 'Home with quick picks', album: 'An album page', player: 'The player', lyrics: 'Synced lyrics',
    library: 'The library', search: 'Search across sources', 'home-playing': 'Home while a song plays',
  };
  const COLUMNS = 9;
  const PER_COLUMN = 4;
  const theme = () => (document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light');
  const src = (name) => `./assets/shots/wanda/${theme()}/${name}.webp`;

  for (let c = 0; c < COLUMNS; c++) {
    const column = document.createElement('div');
    column.className = 'wall-col' + (c % 2 ? ' down' : '');
    const strip = document.createElement('div');
    strip.className = 'wall-strip';
    strip.style.setProperty('--dur', `${60 + ((c * 7) % 4) * 9}s`);
    // The same screens twice in a row, so the loop has no seam.
    for (let copy = 0; copy < 2; copy++) {
      for (let i = 0; i < PER_COLUMN; i++) {
        const name = SCREENS[(c * 3 + i) % SCREENS.length];
        const img = document.createElement('img');
        img.dataset.screen = name;
        img.src = src(name);
        img.alt = copy ? '' : ALT[name];
        img.loading = 'lazy';
        img.decoding = 'async';
        strip.append(img);
      }
    }
    column.append(strip);
    wall.append(column);
  }

  new MutationObserver(() => {
    wall.querySelectorAll('img').forEach((img) => { img.src = src(img.dataset.screen); });
  }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });

  const section = document.getElementById('tour');
  const pause = document.getElementById('wall-pause');
  pause.addEventListener('click', () => {
    const paused = section.classList.toggle('paused');
    pause.querySelector('.material-symbols-rounded').textContent = paused ? 'play_arrow' : 'pause';
    pause.querySelector('.btn-label').textContent = paused ? 'Play' : 'Pause';
  });
})();
