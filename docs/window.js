// The dashboard's window: its bar turns the page shown under it, and every capture exists in the
// site's three themes, wide and for a phone.
(() => {
  const root = document.documentElement;
  const pages = document.getElementById('window-pages');
  const shot = document.getElementById('window-shot');
  const phone = shot.previousElementSibling;
  const move = pillMark(pages);
  const ALT = {
    social: "Agro's Social page: a raccoon dancing on its planet with the playing record as a ring, beside friends and what they are listening to",
    library: "Agro's Library page: playlists and albums as covers",
    stats: "Agro's Stats page: songs played, hours listened, and the hours of the day they fell in",
  };
  let current = pages.querySelector('[aria-pressed="true"]');

  function show() {
    const name = `${current.dataset.page}-${root.dataset.theme}.webp`;
    phone.srcset = `./assets/shots/agro/phone-${name}`;
    shot.src = `./assets/shots/agro/${name}`;
    shot.alt = ALT[current.dataset.page];
    move(current);
  }
  pages.addEventListener('click', (e) => {
    const next = e.target.closest('button');
    if (!next || next === current) return;
    current.setAttribute('aria-pressed', 'false');
    next.setAttribute('aria-pressed', 'true');
    current = next;
    shot.addEventListener('load', () => shot.classList.add('turning'), { once: true });
    show();
  });
  shot.addEventListener('animationend', () => shot.classList.remove('turning'));
  new MutationObserver(show).observe(root, { attributes: true, attributeFilter: ['data-theme'] });
  show();
})();
