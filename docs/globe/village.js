// Who stands where: groves, houses and flowers on dry land, the same every time for one planet.
import { mix, step } from './shapes.js';
import { toy } from './toys.js';

const { PI, sin, cos, sqrt, hypot, floor } = Math;

function dice(seed) {
  let h = floor(seed * 1000);
  return () => {
    h = (h + 0x6d2b79f5) >>> 0;
    let t = Math.imul(h ^ (h >>> 15), 1 | h);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// how much room each takes, how far from the water it stays, and how near the top it may stand: the
// dancer is up there, and nothing tall may pass in front of its feet
const ROOM = {
  roundTree: [0.115, 0.075, 0.74], tallTree: [0.1, 0.075, 0.74], pine: [0.105, 0.075, 0.74], palm: [0.12, 0.05, 0.74],
  house: [0.17, 0.1, 0.62], lighthouse: [0.13, 0.05, 0.6], windmill: [0.14, 0.1, 0.62], speaker: [0.09, 0.07, 0.8],
  snowman: [0.08, 0.07, 0.8], bush: [0.085, 0.06, 0.88], rock: [0.07, 0.045, 0.88], mushroom: [0.085, 0.06, 0.85], flower: [0.045, 0.055, 0.9],
};

/** Places for a world's toys: `{ kind, colours, up, size, turn }`. */
export function village(world, { coast }) {
  const rnd = dice(world.seed), placed = [], spots = [];
  for (let i = 0; i < 900; i++) { // even all over the globe
    const y = 1 - (2 * (i + 0.5)) / 900, r = sqrt(1 - y * y), a = i * PI * (3 - sqrt(5));
    const up = [r * sin(a), y, r * cos(a)], dry = coast(...up);
    if (dry > 0.045) spots.push({ up, dry, luck: rnd() });
  }
  spots.sort((a, b) => a.luck - b.luck);
  const far = (a, b) => hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  function put([kind, ...colours], size, near) {
    const [room, shore, top] = ROOM[kind], from = near ? [...spots].sort((a, b) => far(a.up, near) - far(b.up, near)).slice(0, 40) : spots;
    const spot = from.find(({ up, dry }) => dry > shore && up[1] < top && up[1] > -0.97 && placed.every((p) => far(p.up, up) > (p.room + room * size) * 0.92));
    if (!spot) return null;
    placed.push({ kind, colours, up: spot.up, size, room: room * size, turn: (rnd() - 0.5) * 0.9 });
    return spot.up;
  }
  const pick = (list) => list[floor(rnd() * list.length)];
  function beside(first, many, list, least, more) {
    if (first) for (let k = 0; k < many; k++) put(pick(list), least + rnd() * more, first);
  }
  for (const home of world.homes) put(home, 1.1);
  for (let g = 0; g < 12; g++) { // groves: a tree, then others beside it
    const first = put(pick(world.trees), 0.95 + rnd() * 0.25);
    beside(first, floor(rnd() * 3) + 1, world.trees, 0.72, 0.35);
    beside(first, 1, world.low, 0.8, 0.3);
  }
  for (let g = 0; g < 9; g++) beside(put(pick(world.small), 0.8 + rnd() * 0.45), 2, world.flowers, 1.1, 0.4);
  for (let g = 0; g < 12; g++) put(pick(world.flowers), 1.1 + rnd() * 0.4);
  return placed;
}

/** `side` degrees round from the top, and `far` degrees behind it. */
const behind = (side, far) => {
  const a = (side * PI) / 180, d = (far * PI) / 180;
  return [sin(a), cos(a) * cos(d), -cos(a) * sin(d)];
};

/** What whoever stands on the top of a planet sees behind them: groves and a house along the horizon. */
export function skyline(world) {
  const far = ([kind, ...colours]) => [kind, ...colours.map((c) => mix(c, '#ffffff', 0.22))]; // the air in between
  const rnd = dice(world.seed + 40), places = [];
  const pick = (list) => list[floor(rnd() * list.length)];
  function put([kind, ...colours], side, far, size) {
    const up = behind(side, far), l = hypot(up[0], up[2]) || 1;
    // its front looks at us, wherever on the ground it stands
    const down = [(up[0] / l) * up[1], -l, (up[2] / l) * up[1]], aside = [up[2] / l, 0, -up[0] / l], dot = (a, b) => a[2] - up[2] * (up[0] * b[0] + up[1] * b[1] + up[2] * b[2]);
    const turn = Math.atan2(dot(aside, aside), dot(down, down)) + (rnd() - 0.5) * 0.5;
    places.push({ kind, colours, up, size, room: ROOM[kind][0] * size, turn });
  }
  // two groves and a house on each side; the middle stays open, somebody stands there
  world.homes.slice(0, 2).forEach((home, i) => put(home, [-25, 27][i], 11, 0.4));
  for (const [from, to] of [[-39, -29], [-20, -9], [10, 22], [32, 41]]) {
    for (let side = from; side <= to; side += 3 + rnd() * 1.6) put(far(pick(world.trees)), side, 13 + rnd() * 5, 0.3 + rnd() * 0.12);
    put(far(pick(world.low)), from + rnd() * (to - from), 9, 0.42);
  }
  for (const side of [-31, -14, 16, 33]) put(pick(world.small), side, 8, 0.3);
  for (const side of [-35, -21, -11, 12, 20, 24, 37]) put(pick(world.flowers), side + rnd() * 2, 5 + rnd() * 3, 0.44);
  return places;
}

/** A toy's corners on the globe, 9 numbers each: place, way up, colour. */
export function standing(places) {
  const corners = [], ids = [];
  for (const { kind, colours, up, size, turn, height } of places) {
    const { at, up: ways, hue, ids: own } = toy(kind, ...colours), first = corners.length / 9;
    // its front looks down the globe, towards whoever sees it from above
    const l = hypot(up[0], up[2]) || 1, down = [(up[0] / l) * up[1], -l, (up[2] / l) * up[1]], side = [up[2] / l, 0, -up[0] / l];
    const c = cos(turn), s = sin(turn), foot = height - 0.004;
    const place = (x, y, z) => [0, 1, 2].map((k) => side[k] * (x * c + z * s) + up[k] * y + down[k] * (z * c - x * s));
    for (let i = 0; i < at.length; i += 3) {
      const p = place(at[i] * size, at[i + 1] * size, at[i + 2] * size), w = place(ways[i], ways[i + 1], ways[i + 2]);
      const light = kind === 'cloud' || hue[i] > 5 ? 1 : 0.72 + 0.28 * step(-0.01, 0.07, at[i + 1]); // darker where it meets the ground
      corners.push(p[0] + up[0] * foot, p[1] + up[1] * foot, p[2] + up[2] * foot, w[0], w[1], w[2], hue[i] * light, hue[i + 1] * light, hue[i + 2] * light);
    }
    for (const i of own) ids.push(first + i);
  }
  return { corners: new Float32Array(corners), ids: new Uint32Array(ids) };
}
