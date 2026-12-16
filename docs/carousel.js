// The "See it in action" carousel. Each screen's distance from the middle drives its size and fade
// (--p, read by carousel.css). It moves on by itself every few seconds while it is on screen,
// stops for a while once the visitor scrolls, swipes or clicks it, and can be paused outright.
// Reduced-motion visitors get no autoplay and no rise-in.
(() => {
  const rail = document.getElementById('tour-rail');
  if (!rail) return;
  const items = [...rail.children];
  const calm = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const pauseButton = document.getElementById('tour-pause');
  const STEP_MS = 3200;
  const RESUME_MS = 8000;
  let frame = 0;

  const middleOf = (el) => el.offsetLeft + el.offsetWidth / 2;
  const railMiddle = () => rail.scrollLeft + rail.clientWidth / 2;
  function paint() {
    frame = 0;
    const mid = railMiddle();
    for (const item of items) {
      const away = Math.min(Math.abs(middleOf(item) - mid) / item.offsetWidth, 1);
      item.style.setProperty('--p', (1 - away).toFixed(3));
    }
  }
  rail.addEventListener('scroll', () => { if (!frame) frame = requestAnimationFrame(paint); }, { passive: true });
  window.addEventListener('resize', paint);
  paint();

  function centred() {
    const mid = railMiddle();
    return items.reduce((best, item, i) =>
      Math.abs(middleOf(item) - mid) < Math.abs(middleOf(items[best]) - mid) ? i : best, 0);
  }
  function go(index) {
    const item = items[(index + items.length) % items.length];
    rail.scrollTo({ left: middleOf(item) - rail.clientWidth / 2, behavior: calm ? 'auto' : 'smooth' });
  }

  // A screen off to the side comes to the middle when clicked; the middle one opens full size.
  rail.addEventListener('click', (e) => {
    const item = e.target.closest('figure');
    if (!item || items.indexOf(item) === centred()) return;
    e.stopPropagation();
    go(items.indexOf(item));
    hold();
  }, true);
  rail.addEventListener('keydown', (e) => {
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    e.preventDefault();
    go(centred() + (e.key === 'ArrowRight' ? 1 : -1));
    hold();
  });
  document.querySelectorAll('[data-scroll]').forEach((button) => {
    button.addEventListener('click', () => { go(centred() + Number(button.dataset.scroll)); hold(); });
  });

  // Autoplay
  let visible = false, hovered = false, paused = calm, heldUntil = 0, timer = null;
  function schedule() {
    clearTimeout(timer);
    if (paused || !visible || document.hidden) return;
    timer = setTimeout(() => {
      if (!hovered && Date.now() >= heldUntil) go(centred() + 1);
      schedule();
    }, STEP_MS);
  }
  function hold() { heldUntil = Date.now() + RESUME_MS; }
  ['pointerdown', 'wheel', 'touchstart'].forEach((type) => rail.addEventListener(type, hold, { passive: true }));
  rail.addEventListener('mouseenter', () => { hovered = true; });
  rail.addEventListener('mouseleave', () => { hovered = false; });
  document.addEventListener('visibilitychange', schedule);
  pauseButton.hidden = calm;
  pauseButton.addEventListener('click', () => {
    paused = !paused;
    pauseButton.querySelector('.material-symbols-rounded').textContent = paused ? 'play_arrow' : 'pause';
    pauseButton.setAttribute('aria-label', paused ? 'Play the slideshow' : 'Pause the slideshow');
    schedule();
  });

  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; schedule(); }, { threshold: 0.4 }).observe(rail);

  if (!calm) {
    items.forEach((item, i) => item.style.setProperty('--i', i));
    rail.classList.add('will-rise');
    new IntersectionObserver(([entry], observer) => {
      if (!entry.isIntersecting) return;
      rail.classList.add('risen');
      observer.disconnect();
    }, { threshold: 0.25 }).observe(rail);
  }
})();
