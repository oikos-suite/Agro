// The toys that stand on a planet, each built on its feet at the origin.
import { arch, ball, joined, mix, moved, painted, puff, shifted, slab, turned } from './shapes.js';

const { sin, cos, PI } = Math;
const WHITE = '#fffaf2', SHADE = '#eee0ea', DOOR = '#a8705a', GOLD = '#ffc53a';
const around = (n, make) => Array.from({ length: n }, (_, i) => make((2 * PI * i) / n));
const turnedY = (shape, a) => moved(shape, (x, y, z) => [x * cos(a) + z * sin(a), y, z * cos(a) - x * sin(a)]);
const turnedZ = (shape, a) => moved(shape, (x, y, z) => [x * cos(a) - y * sin(a), x * sin(a) + y * cos(a), z]);

/** Something that gives light at night: light.js knows it by its colour, 10 too high. */
const lamp = (shape) => ({ ...shape, hue: shape.hue.map((v) => v + 10) });

const trunk = (h, r) => painted(turned([[r * 1.7, -0.05], [r * 1.45, 0], [r, h * 0.3], [r * 0.85, h]], 8, 5), '#b98263', '#9a6650', 0, h);
const leaves = (leaf, balls, from, to) => painted(puff(balls), mix(leaf, '#ffffff', 0.1), mix(leaf, '#4a3a8c', 0.2), from, to);
const door = (w, h, z) => painted(shifted(slab(arch(w, h), 0.02, w * 0.14, z), 0, -0.003, 0), DOOR);

/** One leaf of a palm, along +X: a ball drawn out along a curve that rises, then droops. */
const frond = () => moved(ball(0, 0, 0, 1, 1, 1, 4), (x, y, z) => {
  const t = (x + 1) / 2, side = z * 0.052;
  return [0.155 * t, 0.055 * sin(t * 2.3) - 0.075 * t * t + y * 0.011 - Math.abs(side) * 0.3, side];
}, (x, y, z) => { const l = Math.hypot(x * 0.1, y, z * 0.35); return [(x * 0.1) / l, y / l, (z * 0.35) / l]; });

const TOYS = {
  roundTree: (leaf) => [trunk(0.13, 0.024), leaves(leaf, [[0, 0.2, 0, 0.108], [-0.082, 0.155, 0, 0.07], [0.088, 0.163, 0.01, 0.074], [0.012, 0.15, 0.07, 0.066]], 0.09, 0.32)],
  tallTree: (leaf) => [trunk(0.12, 0.022), leaves(leaf, [[0, 0.21, 0, 0.084], [0, 0.175, 0, 0.088], [0, 0.25, 0, 0.074]], 0.09, 0.34)],
  // with a second colour, snow lies on every storey
  pine: (leaf, tip) => [trunk(0.1, 0.024), ...[[0.06, 0.105, 0.12], [0.135, 0.084, 0.11], [0.205, 0.06, 0.115]].map(([y, r, h]) =>
    painted(turned([[0, y + 0.012], [r * 0.8, y], [r, y + 0.012], [r * 0.93, y + 0.032], [r * 0.42, y + h * 0.72], [r * 0.12, y + h], [0, y + h * 1.02]]), tip ?? mix(leaf, '#ffffff', 0.08), mix(leaf, '#3a3a7c', 0.24), y, y + h * (tip ? 0.75 : 1)))],
  bush: (leaf) => [painted(puff([[0, 0.035, 0, 0.052], [-0.05, 0.022, -0.005, 0.038], [0.052, 0.024, 0, 0.042]], 0.012, 5), mix(leaf, '#ffffff', 0.08), mix(leaf, '#4a3a8c', 0.18), 0, 0.09)],
  rock: (colour) => [painted(puff([[0, 0.012, 0, 0.045], [0.036, 0.004, 0.008, 0.03], [-0.018, 0.03, 0, 0.03]], 0.012, 4), colour, mix(colour, '#8a84b8', 0.45), 0, 0.07)],
  flower: (petal) => [
    painted(turned([[0.0055, -0.02], [0.0045, 0.05]], 5, 1), '#7cc58f'),
    ...around(5, (a) => painted(ball(sin(a) * 0.019, 0.056 + cos(a) * 0.019, 0, 0.0145, 0.0145, 0.008, 2), petal)),
    painted(ball(0, 0.056, 0.005, 0.0115, 0.0115, 0.008, 2), GOLD)],
  mushroom: (cap) => [
    painted(turned([[0.034, -0.03], [0.036, 0], [0.026, 0.045], [0.024, 0.085]], 12, 5), '#fff6ea', '#ead9d6', 0, 0.08),
    painted(turned([[0, 0.078], [0.05, 0.074], [0.078, 0.07], [0.084, 0.082], [0.072, 0.115], [0.04, 0.143], [0, 0.152]]), cap, mix(cap, '#7a2a6a', 0.18), 0.07, 0.15),
    ...[[1.9, 0.055, 0.123, 0.016], [1.1, 0.066, 0.108, 0.012], [2.75, 0.068, 0.106, 0.011], [1.5, 0.018, 0.148, 0.013], [-0.2, 0.06, 0.118, 0.014], [-1.4, 0.06, 0.118, 0.015]].map(([a, r, y, s]) => painted(ball(cos(a) * r, y, sin(a) * r, s, s * 0.62, s, 2), WHITE))],
  house: (roof) => [
    painted(turned([[0.1, -0.05], [0.104, 0], [0.1, 0.1], [0.088, 0.15]], 26, 6), WHITE, SHADE, 0, 0.12),
    painted(turned([[0, 0.13], [0.1, 0.125], [0.146, 0.112], [0.152, 0.126], [0.12, 0.17], [0.07, 0.232], [0.026, 0.278], [0, 0.29]], 26, 16), mix(roof, '#ffffff', 0.06), mix(roof, '#8a2a5a', 0.16), 0.11, 0.27),
    painted(shifted(turned([[0.021, 0.17], [0.02, 0.255], [0.026, 0.262], [0.024, 0.274], [0, 0.274]], 10, 8), 0.075, 0, -0.035), WHITE),
    shifted(door(0.033, 0.086, 0.112), -0.022, 0, 0),
    painted(ball(-0.004, 0.038, 0.114, 0.0055, 0.0055, 0.0055, 2), GOLD),
    painted(ball(0.052, 0.078, 0.088, 0.024, 0.024, 0.012), roof),
    lamp(painted(ball(0.054, 0.078, 0.094, 0.0165, 0.0165, 0.012, 3), '#8fd6f2'))],
  palm: (leaf) => [
    painted(turned([[0.03, -0.05], [0.024, 0.02], [0.017, 0.12], [0.015, 0.235]], 8, 6), '#cf9d74', '#a8765a', 0, 0.2),
    ...around(7, (a) => shifted(painted(turnedY(frond(), a + 0.25), mix(leaf, '#ffffff', 0.12), mix(leaf, '#2a4a7c', 0.2), -0.045, 0.03), 0, 0.232, 0)),
    ...[2, 1].map((a) => painted(ball(cos(a) * 0.024, 0.222, sin(a) * 0.024, 0.017, 0.017, 0.017, 2), '#a56a4c'))],
  lighthouse: (roof) => [
    painted(turned([[0.064, -0.05], [0.06, 0], [0.042, 0.19]], 22, 6), WHITE, SHADE, 0, 0.1),
    painted(turned([[0, 0.186], [0.054, 0.187], [0.058, 0.194], [0.054, 0.202], [0, 0.203]], 22, 8), WHITE),
    lamp(painted(turned([[0.032, 0.2], [0.032, 0.238]], 16, 1), '#ffe08a')),
    painted(turned([[0, 0.236], [0.044, 0.234], [0.042, 0.25], [0.012, 0.282], [0, 0.285]], 22), roof),
    ...[[0.05, 0.0555, 0.051], [0.125, 0.0485, 0.0445]].map(([y, a, b]) => painted(turned([[a - 0.004, y], [a + 0.0025, y + 0.003], [b + 0.0025, y + 0.035], [b - 0.004, y + 0.038]], 22, 5), roof)),
    door(0.017, 0.042, 0.068)],
  windmill: (roof) => [
    painted(turned([[0.074, -0.05], [0.07, 0], [0.048, 0.17]], 22, 6), WHITE, SHADE, 0, 0.1),
    painted(turned([[0, 0.165], [0.05, 0.162], [0.06, 0.17], [0.048, 0.205], [0.02, 0.226], [0, 0.228]], 22), roof),
    door(0.021, 0.055, 0.079),
    ...around(4, (a) => painted(shifted(turnedZ(slab([[-0.006, 0.012], [0.006, 0.012], [0.02, 0.05], [0.017, 0.125], [-0.017, 0.125], [-0.02, 0.05]], 0.008, 0.003), a - 0.5), 0, 0.178, 0.079), '#fff3df')),
    painted(ball(0, 0.178, 0.08, 0.014, 0.014, 0.014, 3), GOLD)],
  snowman: () => [
    painted(ball(0, 0.04, 0, 0.05, 0.05, 0.05, 6), '#ffffff', '#dfe6fb', 0, 0.1), painted(ball(0, 0.115, 0, 0.036, 0.036, 0.036, 5), '#ffffff'),
    painted(turned([[0.026, 0.078], [0.04, 0.081], [0.041, 0.09], [0.026, 0.096]], 18, 6), '#ee6a6a'),
    ...[-0.012, 0.012].map((x) => painted(ball(x, 0.122, 0.033, 0.0045, 0.0045, 0.0045, 2), '#33292f')),
    painted(ball(0, 0.112, 0.04, 0.005, 0.005, 0.014, 2), '#ff9a4a')],
  speaker: (colour) => [
    painted(slab([[0.043, -0.02], [0.043, 0.135], [-0.043, 0.135], [-0.043, -0.02]], 0.066, 0.012, 0.033), colour, mix(colour, '#4a2a7c', 0.16), 0, 0.13),
    ...[[0.045, 0.03], [0.103, 0.017]].flatMap(([y, r]) => [painted(ball(0, y, 0.034, r, r, 0.007), '#3b3560'), painted(ball(0, y, 0.04, r * 0.42, r * 0.42, 0.006, 3), WHITE)])],
  cloud: () => [painted(puff([[0, 0.02, 0, 0.1], [-0.12, -0.01, 0, 0.068], [0.115, 0, 0.01, 0.08], [0.2, -0.025, 0, 0.05], [0.03, -0.02, 0.06, 0.07]], 0.02, 9), '#ffffff', '#e4defb', -0.08, 0.06)],
};

const built = new Map();
/** `toy('house', '#ff7f5f')`: made once for each colour. */
export function toy(kind, ...colours) {
  const key = [kind, ...colours].join(' ');
  if (!built.has(key)) built.set(key, joined(TOYS[kind](...colours)));
  return built.get(key);
}
