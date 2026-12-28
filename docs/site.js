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
  if (e.key === 'Escape') setDownloads(false);
});

const connectDialog = document.getElementById('connect-dialog');
const input = document.getElementById('instance-input');

function openModal() { connectDialog.showModal(); input.focus(); }
function closeModal() { connectDialog.close(); }
function connect() {
  let val = input.value.trim();
  if (!val) return;
  if (!/^https?:\/\//i.test(val)) val = 'https://' + val;
  window.location.href = val;
}
input.addEventListener('keydown', (e) => { if (e.key === 'Enter') connect(); });

