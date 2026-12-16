// Home page behaviour: the download menu and the Connect dialog.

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

