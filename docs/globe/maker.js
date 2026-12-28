// Works out a planet's shape away from the page, which would freeze meanwhile: a worker that is asked
// for one thing, a world's name or 'clouds', hands its numbers over and goes away.
import { ground, relief } from './ground.js';
import { linear } from './shapes.js';
import { standing, village } from './village.js';
import { WORLDS } from './worlds.js';

const { sin, cos } = Math;

function planet(world) {
  const shape = relief(world);
  const places = village(world, shape).map((t) => ({ ...t, height: 1 + shape.rise(...t.up) }));
  const feet = places.map(({ up, room, kind }) => [...up, room * (kind === 'flower' ? 0.5 : 0.95)]);
  return { colours: Object.entries(world.colours).map(([name, hex]) => [name, linear(hex)]), parts: [ground(shape, feet), standing(places)] };
}

function clouds() {
  const places = [[0.62, 0.4, 1.25, 1.36], [-0.5, 2.3, 1, 1.4], [0.5, 4.1, 0.95, 1.4], [-0.72, 5.2, 0.8, 1.34]];
  return { parts: [standing(places.map(([y, a, size, height]) => ({ kind: 'cloud', colours: [], up: [cos(y) * sin(a), sin(y), cos(y) * cos(a)], size, turn: 0, height })))] };
}

addEventListener('message', ({ data: name }) => {
  const made = name === 'clouds' ? clouds() : planet(WORLDS[name]);
  postMessage(made, made.parts.flatMap(({ corners, ids }) => [corners.buffer, ids.buffer]));
  close();
});
