// The site's dialogs are native <dialog>s: the browser keeps the focus inside, and closes them on
// Escape. A click beside one closes it too; it reaches the dialog itself, outside its box.
document.addEventListener('click', (e) => {
  const dialog = e.target;
  if (!(dialog instanceof HTMLDialogElement)) return;
  const box = dialog.getBoundingClientRect();
  const inside = e.clientX >= box.left && e.clientX <= box.right && e.clientY >= box.top && e.clientY <= box.bottom;
  if (!inside) dialog.close();
});
