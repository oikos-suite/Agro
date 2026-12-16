// Builds the "See it in action" wall: columns of real Wanda screens, every other column drifting
// the other way, each at its own pace. shots.js points each screen at the page's theme, light or
// dark. Hovering the wall or pressing pause stops the drift.
(() => {
  const wall = document.getElementById('wall');
  if (!wall) return;
  const SCREENS = [
    'home', 'album', 'player', 'lyrics', 'library', 'search', 'hold-menu',
    'queue', 'friends', 'playlist', 'jam', 'home-playing', 'playlists', 'collab-sheet', 'settings',
  ];
  const ALT = {
    home: 'Home with quick picks', album: 'An album page', player: 'The player', lyrics: 'Synced lyrics',
    library: 'The library, by album', search: 'Search across sources', 'hold-menu': "A track's long-press menu",
    queue: 'The queue', playlist: 'A playlist', 'home-playing': 'Home while a song plays',
    playlists: 'Playlists from every source', settings: 'Settings', friends: 'Friends, and who is listening now',
    jam: 'A jam room everyone hears at once', 'collab-sheet': 'Who can edit a shared playlist',
  };
  const COLUMNS = 9;
  const PER_COLUMN = 4;

  for (let c = 0; c < COLUMNS; c++) {
    const column = document.createElement('div');
    column.className = 'wall-col' + (c % 2 ? ' down' : '');
    const strip = document.createElement('div');
    strip.className = 'wall-strip';
    strip.style.setProperty('--dur', `${60 + ((c * 7) % 4) * 9}s`);
    // The same screens twice in a row, so the loop has no seam.
    for (let copy = 0; copy < 2; copy++) {
      for (let i = 0; i < PER_COLUMN; i++) {
        const name = SCREENS[(c * PER_COLUMN + i) % SCREENS.length];
        const img = document.createElement('img');
        img.dataset.shot = name;
        img.alt = copy ? '' : ALT[name];
        img.loading = 'lazy';
        img.decoding = 'async';
        strip.append(img);
      }
    }
    column.append(strip);
    wall.append(column);
  }

  const section = document.getElementById('tour');
  const pause = document.getElementById('wall-pause');
  pause.addEventListener('click', () => {
    const paused = section.classList.toggle('paused');
    pause.querySelector('.material-symbols-rounded').textContent = paused ? 'play_arrow' : 'pause';
    pause.querySelector('.btn-label').textContent = paused ? 'Play' : 'Pause';
  });
})();
