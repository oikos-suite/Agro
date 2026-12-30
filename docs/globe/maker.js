// Works out a planet's shape away from the page, which would freeze meanwhile: a worker that is asked
// for one thing, a world's name or 'clouds', hands its numbers over and goes away.
import { ground, relief } from './ground.js';
import { linear, mix } from './shapes.js';
import { skyline, standing, village } from './village.js';
import { WORLDS } from './worlds.js';

const { sin, cos } = Math;

function planet(world) {
  const shape = relief(world);
  const places = village(world, shape).map((t) => ({ ...t, height: 1 + shape.rise(...t.up) }));
  const feet = places.map(({ up, room, kind }) => [...up, room * (kind === 'flower' ? 0.5 : 0.95)]);
  return { colours: Object.entries(world.colours).map(([name, hex]) => [name, linear(hex)]), parts: [ground(shape, feet), standing(places)] };
}

/** The top of a planet, as large as a page: the ground all around where one stands, and what is behind. */
function top(world) {
  const shape = relief({ ...world, land: [[0, 90, 1.3]], lakes: [], hills: [[-15, 104, 0.2, 0.03], [22, 106, 0.22, 0.035]] });
  const places = skyline(world).map((t) => ({ ...t, height: 1 + shape.rise(...t.up) }));
  const feet = places.map(({ up, room }) => [...up, room * 0.95]);
  return { colours: Object.entries(world.colours).map(([name, hex]) => [name, linear(mix(hex, '#ffffff', 0.08))]), parts: [ground(shape, feet, patch(48, 52, 26)), standing(places)] };
}

/** A sheet of ground around the top, `side` degrees to the left and right, `far` behind and `near` in front. */
function patch(side, near, far, n = 110, m = 88) {
  const at = [], ids = [];
  for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) {
    const a = ((i / n) * 2 - 1) * side * (Math.PI / 180), d = (-near + (j / m) * (near + far)) * (Math.PI / 180);
    at.push(sin(a), cos(a) * cos(d), -cos(a) * sin(d));
    if (i < n && j < m) { const k = j * (n + 1) + i; ids.push(k, k + 1, k + n + 1, k + 1, k + n + 2, k + n + 1); }
  }
  return { at, ids };
}

function clouds() {
  const places = [[0.62, 0.4, 1.25, 1.36], [-0.5, 2.3, 1, 1.4], [0.5, 4.1, 0.95, 1.4], [-0.72, 5.2, 0.8, 1.34]];
  return { parts: [standing(places.map(([y, a, size, height]) => ({ kind: 'cloud', colours: [], up: [cos(y) * sin(a), sin(y), cos(y) * cos(a)], size, turn: 0, height })))] };
}

addEventListener('message', ({ data: name }) => {
  const [world, view] = name.split(':');
  const made = name === 'clouds' ? clouds() : view ? top(WORLDS[world]) : planet(WORLDS[world]);
  postMessage(made, made.parts.flatMap(({ corners, ids }) => [corners.buffer, ids.buffer]));
  close();
});
