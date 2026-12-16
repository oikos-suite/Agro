// Home page behaviour: the download menu, the Connect dialog and the screenshot rail's arrows.

const downloadMenu = document.getElementById('download-menu');
const downloadTrigger = downloadMenu.querySelector('button');

function setDownloads(open) {
  downloadMenu.classList.toggle('open', open);
  downloadTrigger.setAttribute('aria-expanded', String(open));
}
function toggleDownloads(e) {
  e.stopPropagation();
  setDownloads(!downloadMenu.classList.contains('open'));
}
document.addEventListener('click', (e) => {
  if (!downloadMenu.contains(e.target)) setDownloads(false);
});
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') { setDownloads(false); closeModal(); closeLegal(); }
});

const backdrop = document.getElementById('modal-backdrop');
const input = document.getElementById('instance-input');

function openModal() { backdrop.classList.add('open'); input.focus(); }
function closeModal() { backdrop.classList.remove('open'); }
function handleBackdropClick(e) { if (e.target === backdrop) closeModal(); }
function connect() {
  let val = input.value.trim();
  if (!val) return;
  if (!/^https?:\/\//i.test(val)) val = 'https://' + val;
  window.location.href = val;
}
input.addEventListener('keydown', (e) => { if (e.key === 'Enter') connect(); });

// One press moves the rail by about one screen's worth of phones.
const rail = document.getElementById('tour-rail');
document.querySelectorAll('[data-scroll]').forEach((button) => {
  button.addEventListener('click', () => {
    const step = Math.max(rail.clientWidth * 0.8, 280) * Number(button.dataset.scroll);
    rail.scrollBy({ left: step, behavior: 'smooth' });
  });
});

// The rail's screens rise in one after another the first time the rail scrolls into view.
if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
  rail.classList.add('will-rise');
  new IntersectionObserver(([entry], observer) => {
    if (!entry.isIntersecting) return;
    rail.classList.add('risen');
    observer.disconnect();
  }, { threshold: 0.25 }).observe(rail);
}
