// Keeps planets turning: one loop for all of a page's canvases, asleep while none of them is on
// screen or has anything to play. It draws less finely, or holds still, where that is too much work.
import { painter } from './painter.js';

const TURN = (2 * Math.PI) / 48, BEAT = 0.62, SPIN = (2 * Math.PI) / 7.44; // seconds: once around, one beat, one turn of the record

/** A cover for the record to wear: the picture at `url`, or plain amber to pink if it cannot be read. */
export function sleeve(url) {
  const image = new Image();
  image.crossOrigin = 'anonymous'; // the graphics card may only read what the other server lets us read
  image.src = url;
  return image.decode().then(() => image, () => {
    const plain = document.createElement('canvas'), context = plain.getContext('2d'), hue = context.createLinearGradient(0, 0, 0, 64);
    plain.width = plain.height = 64;
    hue.addColorStop(0, '#ffc53a');
    hue.addColorStop(1, '#ff9db2');
    context.fillStyle = hue;
    context.fillRect(0, 0, 64, 64);
    return plain;
  });
}

/** Null where the browser cannot draw in 3D. */
export function turntable() {
  const paints = painter(() => { if (!waiting) shown.forEach(draw); });
  if (!paints) return null;
  const { paint, horizon } = paints;
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const globes = new Map(), shown = new Set();
  let sharp = Math.min(devicePixelRatio || 1, 2), waiting = 0, last = 0, late = 0, still = false;

  function draw(globe) {
    if (globe.ground) { ground(globe); return; }
    const { canvas, context, planet, image, reach, lean, spin, played } = globe;
    const size = Math.round(canvas.clientWidth * sharp);
    if (!size || !(planet || image)) return;
    if (canvas.width !== size) canvas.width = canvas.height = size;
    const sway = Math.sin((played * Math.PI) / (BEAT * 8)) * 0.028;
    const drawn = paint(context, size, { planet, image, reach, spin, lean: lean + sway, turn: played * SPIN });
    hear(globe, drawn);
  }
  /** `ground` says how large the globe is and how far down its top stands, in the page's pixels, and the
      colour of its light. It holds still. */
  function ground(globe) {
    const { canvas, context, planet } = globe, { radius, sky, hour } = globe.ground(canvas);
    const wide = Math.round(canvas.clientWidth * sharp), tall = Math.round(canvas.clientHeight * sharp);
    if (!wide || !tall || !planet) return;
    if (canvas.width !== wide || canvas.height !== tall) { canvas.width = wide; canvas.height = tall; }
    hear(globe, horizon(context, { wide, tall, planet, radius: radius * sharp, sky: sky * sharp, hour }));
  }
  function hear(globe, drawn) {
    if (drawn === globe.drawn) return;
    globe.drawn = drawn;
    globe.onDrawn(drawn);
  }

  /** Too much for this machine? Fewer points first, and if that is not enough, hold still. */
  function pace(took) {
    late = took > 24 && took < 1000 ? late + 1 : Math.max(0, late - 1);
    if (late < 30) return;
    late = 0;
    if (sharp > 1) sharp = Math.max(1, sharp * 0.7);
    else still = took > 60;
  }

  const moves = (globe) => globe.playing || globe.held || Math.abs(globe.push) > 1e-4;
  function frame(now) {
    waiting = 0;
    if (last) pace(now - last);
    const past = last ? Math.min((now - last) / 1000, 0.1) : 0;
    last = now;
    for (const globe of shown) {
      if (!moves(globe)) continue;
      const on = globe.playing && globe.drawn ? past : 0; // it starts in the pose of its picture
      globe.played += on;
      if (!globe.held) {
        globe.push *= 0.95;
        globe.spin += globe.push + on * TURN;
      }
      draw(globe);
    }
    wake();
  }
  function wake() {
    if (waiting) return;
    if (!still && !calm.matches && [...shown].some(moves)) waiting = requestAnimationFrame(frame);
    else last = 0;
  }

  const watcher = new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      const globe = globes.get(target);
      if (!globe) continue;
      if (!isIntersecting) { shown.delete(globe); continue; }
      shown.add(globe);
      draw(globe);
    }
    wake();
  }, { rootMargin: '80px' });

  /** It can be spun by hand; a page is still scrolled by dragging up or down on it. */
  function hold(globe) {
    const { canvas } = globe;
    let x = 0;
    canvas.onpointerdown = (e) => { globe.held = true; globe.push = 0; x = e.clientX; canvas.setPointerCapture(e.pointerId); wake(); };
    canvas.onpointermove = (e) => {
      if (!globe.held) return;
      globe.push = ((e.clientX - x) / canvas.clientWidth) * 2 * globe.reach;
      globe.spin += globe.push;
      x = e.clientX;
      if (!waiting) draw(globe);
    };
    canvas.onpointerup = canvas.onpointercancel = () => { globe.held = false; };
  }

  addEventListener('resize', () => { if (!waiting) shown.forEach(draw); });
  calm.addEventListener('change', wake);

  /** Draws on `canvas`: a `planet`, an `image` as the record around it, or the record alone. `reach` is
      how many radii of the planet fit from the middle to the side, `onDrawn` hears when it shows. */
  function add(canvas, options) {
    const globe = { canvas, context: canvas.getContext('2d'), lean: 0.19, playing: true, spin: 0, played: 0, push: 0, held: false, drawn: false, onDrawn() {}, ...options };
    globes.set(canvas, globe);
    if (!globe.ground) hold(globe);
    watcher.observe(canvas);
    return {
      change(changes) {
        Object.assign(globe, changes);
        if (shown.has(globe) && !waiting) draw(globe);
        wake();
      },
      remove() { watcher.unobserve(canvas); globes.delete(canvas); shown.delete(globe); },
    };
  }
  return { add };
}
