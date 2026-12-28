// This page's planets. Each `.orb` holds a picture and a canvas; the globe is drawn on the canvas, and
// the picture stays until then, or for good where a browser cannot draw it.
import { sleeve, turntable } from './turntable.js';

if (document.readyState !== 'complete') await new Promise((go) => { addEventListener('load', go, { once: true }); });

const table = turntable();
for (const canvas of table ? document.querySelectorAll('.orb canvas') : []) {
  const { planet, cover } = canvas.dataset;
  const image = cover ? await sleeve(cover) : null;
  table.add(canvas, { planet, image, reach: image ? 1.95 : 1.5, lean: planet ? 0.19 : 0.05, onDrawn: (drawn) => canvas.parentElement.classList.toggle('is-globe', drawn) });
}
