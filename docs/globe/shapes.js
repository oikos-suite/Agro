// Small rounded shapes, made of plain numbers: `at` (corners), `up` (which way each corner faces),
// `hue` (its colour, in linear light) and `ids` (three corners per triangle). Sizes are in planet
// radii, +Y is up and +Z is the front.

const { PI, sin, cos, hypot, min, max, floor, round } = Math;
const clamp = (x) => min(1, max(0, x));
export const step = (from, to, x) => { const t = clamp((x - from) / (to - from)); return t * t * (3 - 2 * t); };

const channels = (hex) => [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16));
/** `b` over `a` by `t`, as two colours are mixed on a screen. */
export const mix = (a, b, t) => {
  const from = channels(a), to = channels(b);
  return `#${from.map((v, i) => round(v * (1 - t) + to[i] * t).toString(16).padStart(2, '0')).join('')}`;
};
export const linear = (hex) => channels(hex).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));

const G = (1 + Math.sqrt(5)) / 2;
const CORNERS = [[-1, G, 0], [1, G, 0], [-1, -G, 0], [1, -G, 0], [0, -1, G], [0, 1, G], [0, -1, -G], [0, 1, -G], [G, 0, -1], [G, 0, 1], [-G, 0, -1], [-G, 0, 1]];
const SIDES = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
const spheres = new Map();

/** A round ball of 20 × n² even triangles whose neighbours share their corners. */
export function sphere(n) {
  if (spheres.has(n)) return spheres.get(n);
  const at = [], ids = [], seen = new Map();
  const corner = (a, b, c, i, j) => {
    const p = [0, 1, 2].map((k) => (a[k] * (n - i - j) + b[k] * i + c[k] * j) / n), l = hypot(...p);
    const key = p.map((v) => round(v * 1e5)).join();
    if (!seen.has(key)) { seen.set(key, at.length / 3); at.push(p[0] / l, p[1] / l, p[2] / l); }
    return seen.get(key);
  };
  for (const side of SIDES) {
    const [a, b, c] = side.map((i) => CORNERS[i]);
    for (let i = 0; i < n; i++) for (let j = 0; j < n - i; j++) {
      ids.push(corner(a, b, c, i, j), corner(a, b, c, i + 1, j), corner(a, b, c, i, j + 1));
      if (j < n - i - 1) ids.push(corner(a, b, c, i + 1, j), corner(a, b, c, i + 1, j + 1), corner(a, b, c, i, j + 1));
    }
  }
  spheres.set(n, { at, ids });
  return spheres.get(n);
}

export function ball(x, y, z, a, b = a, c = a, n = 4) {
  const { at, ids } = sphere(n), out = { at: [], up: [], ids };
  for (let i = 0; i < at.length; i += 3) {
    const l = hypot(at[i] / a, at[i + 1] / b, at[i + 2] / c);
    out.at.push(x + at[i] * a, y + at[i + 1] * b, z + at[i + 2] * c);
    out.up.push(at[i] / a / l, at[i + 1] / b / l, at[i + 2] / c / l);
  }
  return out;
}

/** Rows of `wide` corners sewn into a skin. */
const sewn = (rows, wide) => {
  const ids = [];
  for (let r = 0; r < rows - 1; r++) for (let i = 0; i < wide - 1; i++) {
    const a = r * wide + i, b = a + wide;
    ids.push(a, b, a + 1, b, b + 1, a + 1);
  }
  return ids;
};

/** Points [radius, height], from the bottom up, turned around the middle. */
export function lathe(points, around) {
  const at = [], up = [];
  points.forEach(([r, y], i) => {
    const [r0, y0] = points[max(0, i - 1)], [r1, y1] = points[min(points.length - 1, i + 1)], l = hypot(r1 - r0, y1 - y0) || 1;
    for (let k = 0; k <= around; k++) {
      const a = (2 * PI * k) / around;
      at.push(r * sin(a), y, r * cos(a));
      up.push(((y1 - y0) / l) * sin(a), (r0 - r1) / l, ((y1 - y0) / l) * cos(a));
    }
  });
  return { at, up, ids: sewn(points.length, around + 1) };
}

/** The same from a few points, with a soft curve drawn through them. */
export function turned(outline, around = 18, steps = 12) {
  const last = outline.length - 1, line = [];
  for (let s = 0; s <= steps; s++) {
    const p = (last * s) / steps, i = min(floor(p), last - 1), t = p - i;
    const [a, b, c, d] = [max(0, i - 1), i, i + 1, min(last, i + 2)].map((k) => outline[k]);
    line.push([0, 1].map((k) => {
      const v = (c[k] - a[k]) / 2, w = (d[k] - b[k]) / 2;
      return (2 * b[k] - 2 * c[k] + v + w) * t ** 3 + (3 * c[k] - 3 * b[k] - 2 * v - w) * t * t + v * t + b[k];
    }));
    line[s][0] = max(0, line[s][0]);
  }
  return lathe(line, around);
}

/** The steps around a slab's edge, front to back: how far in, where along z, and which way they face. */
function rim(depth, soft, z) {
  const quarter = [0, 1, 2, 3].map((k) => (k / 3) * (PI / 2));
  return [
    ...quarter.map((a) => [soft * (1 - sin(a)), z - soft * (1 - cos(a)), sin(a), cos(a)]),
    ...quarter.reverse().map((a) => [soft * (1 - sin(a)), z - depth + soft * (1 - cos(a)), sin(a), -cos(a)]),
  ];
}
/** A flat outline (counterclockwise, never hollow) with soft edges, its front at `z`. */
export function slab(outline, depth, soft, z = 0) {
  const at = [], up = [], n = outline.length, wide = n + 1, rings = rim(depth, soft, z);
  const out = outline.map((p, i) => {
    const [ax, ay] = outline[(i + n - 1) % n], [bx, by] = outline[(i + 1) % n], l = hypot(bx - ax, by - ay);
    return [p[0], p[1], (by - ay) / l, (ax - bx) / l];
  });
  for (const [inset, far, flat, face] of rings) for (let i = 0; i <= n; i++) {
    const [x, y, nx, ny] = out[i % n];
    at.push(x - nx * inset, y - ny * inset, far);
    up.push(nx * flat, ny * flat, face);
  }
  const ids = sewn(rings.length, wide), end = (rings.length - 1) * wide;
  for (let i = 1; i < n - 1; i++) ids.push(0, i, i + 1, end, end + i + 1, end + i);
  return { at, up, ids };
}
export const arch = (w, h, steps = 8) => [[-w, 0], [w, 0], ...Array.from({ length: steps + 1 }, (_, i) => [w * cos((PI * i) / steps), h - w + w * sin((PI * i) / steps)])];

/** Balls [x, y, z, radius] melted into one soft skin, wrapped around the middle of the first. */
export function puff(balls, melt = 0.013, n = 7) {
  const { at: ways, ids } = sphere(n), at = [], up = [], e = 1e-3, [mx, my, mz] = balls[0];
  const away = (x, y, z) => {
    let s = 0;
    for (const [a, b, c, r] of balls) s += Math.exp((r - hypot(x - a, y - b, z - c)) / melt);
    return -melt * Math.log(s);
  };
  for (let i = 0; i < ways.length; i += 3) {
    let far = 0.4, x, y, z;
    for (let k = 0; k < 24; k++) {
      x = mx + ways[i] * far; y = my + ways[i + 1] * far; z = mz + ways[i + 2] * far;
      const gap = away(x, y, z);
      if (Math.abs(gap) < 2e-4) break;
      far -= gap * 0.85;
    }
    const d = [away(x + e, y, z) - away(x - e, y, z), away(x, y + e, z) - away(x, y - e, z), away(x, y, z + e) - away(x, y, z - e)], l = hypot(...d);
    at.push(x, y, z);
    up.push(d[0] / l, d[1] / l, d[2] / l);
  }
  return { at, up, ids };
}

/** One colour, or a slow change from `low` at height `from` to `colour` at height `to`. */
export function painted(shape, colour, low = colour, from = 0, to = 1) {
  const a = linear(low), b = linear(colour), hue = [];
  for (let i = 1; i < shape.at.length; i += 3) { const t = step(from, to, shape.at[i]); hue.push(...a.map((v, k) => v + (b[k] - v) * t)); }
  return { ...shape, hue };
}

/** Every corner sent through `place`, which returns where it goes; `aim` does the same for ways. */
export function moved(shape, place, aim = place) {
  const at = [], up = [];
  for (let i = 0; i < shape.at.length; i += 3) {
    at.push(...place(shape.at[i], shape.at[i + 1], shape.at[i + 2]));
    up.push(...aim(shape.up[i], shape.up[i + 1], shape.up[i + 2]));
  }
  return { ...shape, at, up };
}
export const shifted = (shape, x, y, z) => moved(shape, (a, b, c) => [a + x, b + y, c + z], (a, b, c) => [a, b, c]);

/** Painted shapes put together as one. */
export function joined(shapes) {
  const all = { at: [], up: [], hue: [], ids: [] };
  for (const s of shapes) {
    const first = all.at.length / 3;
    for (const k of ['at', 'up', 'hue']) for (const v of s[k]) all[k].push(v);
    for (const i of s.ids) all.ids.push(first + i);
  }
  return all;
}
