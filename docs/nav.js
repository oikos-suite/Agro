// The header's pill of links: its mark sits under the page being read or, on the home page, under
// the last linked section to have come up past the middle of the screen. At the top there is none.
(() => {
  const nav = document.querySelector('.site-nav');
  const move = pillMark(nav);
  const page = nav.querySelector('[aria-current="page"]');
  if (page) {
    move(page);
    return;
  }

  const links = [...nav.querySelectorAll('a[href^="#"]')];
  const sections = links.map((link) => document.querySelector(link.hash));
  let current;
  function read() {
    const passed = sections.filter((s) => s.getBoundingClientRect().top < window.innerHeight * 0.45);
    const link = links[passed.length - 1];
    if (link === current) return;
    current?.removeAttribute('aria-current');
    link?.setAttribute('aria-current', 'true');
    current = link;
    move(link);
  }
  window.addEventListener('scroll', read, { passive: true });
  read();
})();
