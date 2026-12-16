// The hero phone walks through Wanda the way a person would: Home, an album opening from its
// cover, the player rising from the mini player, its lyrics, then the library and search.
// Each screen enters with the motion Wanda itself uses (data-enter), then the one below it is
// let go. Pauses off-screen and in background tabs; reduced-motion visitors see Home only.
(() => {
  const phone = document.getElementById('stage-phone');
  if (!phone || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const screens = [...phone.querySelectorAll('img')];
  const HOLD_MS = 2600;
  let current = 0;
  let timer = null;
  let visible = false;

  function advance() {
    const from = screens[current];
    current = (current + 1) % screens.length;
    const to = screens[current];
    to.classList.add('entering');
    to.addEventListener('animationend', () => {
      to.classList.replace('entering', 'on');
      from.classList.remove('on');
      schedule();
    }, { once: true });
  }
  function schedule() {
    clearTimeout(timer);
    if (visible && !document.hidden) timer = setTimeout(advance, HOLD_MS);
  }

  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; schedule(); }).observe(phone);
  document.addEventListener('visibilitychange', schedule);
})();
