// The ground of a planet: smooth islands with a round shoulder, never a cliff.
import { sphere, step } from './shapes.js';

const { PI, sin, cos, acos, hypot, exp, max, min } = Math;
const clamp = (x) => min(1, max(0, x));
const ease = (x) => { const t = clamp(x); return t * t * t * (t * (t * 6 - 15) + 10); };

/** `theta` is clockwise from the top, `phi` from the middle of the front (0) to the back (180). */
export const aim = (theta, phi) => {
  const t = (theta * PI) / 180, p = (phi * PI) / 180;
  return [sin(p) * sin(t), sin(p) * cos(t), cos(p)];
};
const apart = (a, x, y, z) => acos(min(1, max(-1, a[0] * x + a[1] * y + a[2] * z)));

/** Two answers for a direction: `coast` (below 0 is water, above is land) and `rise` (height over 1).
    The islands are drawn for the front; the back has the same ones, a third of a turn further round. */
export function relief(world) {
  const spots = (list) => [...list, ...list.map(([theta, phi, ...rest]) => [theta + 120, 180 - phi, ...rest])].map(([theta, phi, r, up]) => [aim(theta, phi), r, up]);
  const land = spots(world.land), lakes = spots(world.lakes), hills = spots(world.hills);

  function coast(vx, vy, vz) {
    const a = vx * 2.1 + world.seed, b = world.seed - vz * 2.1, c = vy * 2.1 + world.seed, w = 0.085; // the coast wanders
    let x = vx + w * sin(b * 2.1 + 1.7 * sin(c)), y = vy + w * sin(a * 2.2 + 1.4 * sin(b)), z = vz - w * sin(c * 2.3 + 1.1 * sin(a * 1.2));
    const l = hypot(x, y, z);
    x /= l; y /= l; z /= l;
    let f = -9;
    for (const [at, r] of land) {
      const g = r - apart(at, x, y, z), h = clamp(0.5 + (0.5 * (g - f)) / 0.2);
      f = f * (1 - h) + g * h + 0.2 * h * (1 - h);
    }
    for (const [at, r] of lakes) {
      const g = apart(at, x, y, z) - r, h = clamp(0.5 - (0.5 * (g - f)) / 0.08);
      f = f * (1 - h) + g * h - 0.08 * h * (1 - h);
    }
    for (const [p, q, s, pace, size, phase] of world.waves) f += size * sin((x * p + y * q + z * s) * pace + phase); // bays and heads
    return f;
  }
  function rise(x, y, z, f = coast(x, y, z)) {
    let h = 0.012 * ease((f + 0.03) / 0.05) + 0.03 * ease((f - 0.03) / 0.075);
    for (const [at, r, up] of hills) h += up * exp(-((apart(at, x, y, z) / r) ** 2) * 1.6) * ease((f - 0.02) / 0.12);
    return f < 0 ? max(h, 0.004) : h;
  }
  return { coast, rise };
}

/** The globe, 9 numbers a corner: place, way up, coast, rise, and how much light the toys leave it.
    `feet` are the toys' places: [x, y, z, radius]. */
export function ground({ coast, rise }, feet, n = 40) {
  const { at, ids } = sphere(n), corners = at.length / 3, out = new Float32Array(corners * 9);
  for (let i = 0; i < corners; i++) {
    const x = at[i * 3], y = at[i * 3 + 1], z = at[i * 3 + 2], f = coast(x, y, z), h = rise(x, y, z, f);
    let light = 1;
    for (const [a, b, c, r] of feet) {
      const d = hypot(x - a, y - b, z - c) / r;
      if (d < 1.8) light *= 1 - 0.55 * (1 - step(0.35, 1.8, d));
    }
    out.set([x * (1 + h), y * (1 + h), z * (1 + h), 0, 0, 0, f, h, light], i * 9);
  }
  // Each corner faces the way its triangles do on average, which is what keeps the hills smooth.
  for (let i = 0; i < ids.length; i += 3) {
    const [a, b, c] = [ids[i] * 9, ids[i + 1] * 9, ids[i + 2] * 9];
    const ux = out[b] - out[a], uy = out[b + 1] - out[a + 1], uz = out[b + 2] - out[a + 2];
    const vx = out[c] - out[a], vy = out[c + 1] - out[a + 1], vz = out[c + 2] - out[a + 2];
    const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
    const side = nx * out[a] + ny * out[a + 1] + nz * out[a + 2] < 0 ? -1 : 1;
    for (const k of [a, b, c]) { out[k + 3] += nx * side; out[k + 4] += ny * side; out[k + 5] += nz * side; }
  }
  return { corners: out, ids: new Uint32Array(ids) };
}
