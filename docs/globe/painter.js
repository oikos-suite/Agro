// Draws planets, one after the other, on a single hidden canvas, and copies each to its place on
// the page: a page may show many planets, but a browser only allows a few of these canvases.
// A picture with a cover and no world is a record on its own, lying flat.
import { ground, relief } from './ground.js';
import { GROUND, RECORD, TOYS } from './light.js';
import { lathe, linear } from './shapes.js';
import { standing, village } from './village.js';

const { PI, sin, cos } = Math;
const PITCH = 0.215; // seen from a little above, so that the dancer has ground to stand on

/** The record's outline: a flat ring with a soft edge. */
function outline(inner, outer, half, soft = 0.018) {
  const round = (r, y, from) => [0, 1, 2, 3].map((k) => { const a = from + (k * PI) / 6; return [r + soft * cos(a), y + soft * sin(a)]; });
  const points = [...round(outer - soft, soft - half, -PI / 2), ...round(outer - soft, half - soft, 0), ...round(inner + soft, half - soft, PI / 2), ...round(inner + soft, soft - half, PI)];
  return [...points, points[0]];
}

export function painter() {
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2', { alpha: true, antialias: true, powerPreference: 'low-power' });
  if (!gl) return null;

  function program([vertex, fragment]) {
    const p = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
      const s = gl.createShader(type);
      gl.shaderSource(s, source);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) || 'The planets cannot be drawn here');
    const at = {}, set = (name) => (at[name] ??= gl.getUniformLocation(p, name));
    return { p, set };
  }
  const toys = program(TOYS), land = program(GROUND), record = program(RECORD);

  function mesh(corners, ids, sizes) {
    const array = gl.createVertexArray(), stride = sizes.reduce((a, b) => a + b) * 4;
    gl.bindVertexArray(array);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    sizes.forEach((size, i) => {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, size, gl.FLOAT, false, stride, sizes.slice(0, i).reduce((a, b) => a + b, 0) * 4);
    });
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, ids, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    return { array, count: ids.length };
  }
  const draw = ({ array, count }) => { gl.bindVertexArray(array); gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_INT, 0); };
  const pairs = ({ at, up }) => new Float32Array(at.flatMap((_, i) => (i % 3 ? [] : [...at.slice(i, i + 3), ...up.slice(i, i + 3)])));

  let clouds;
  const planets = new Map(), covers = new Map(), records = new Map();

  function planet(name, world) {
    if (planets.has(name)) return planets.get(name);
    const shape = relief(world);
    const places = village(world, shape).map((t) => ({ ...t, height: 1 + shape.rise(...t.up) }));
    const g = ground(shape, places.map(({ up, room, kind }) => [...up, room * (kind === 'flower' ? 0.5 : 0.95)])), t = standing(places);
    const made = { ground: mesh(g.corners, g.ids, [3, 3, 3]), toys: mesh(t.corners, t.ids, [3, 3, 3]), colours: Object.entries(world.colours).map(([k, hex]) => [k, linear(hex)]) };
    planets.set(name, made);
    return made;
  }
  function sky() {
    const at = (y, a) => [cos(y) * sin(a), sin(y), cos(y) * cos(a)];
    const c = standing([[0.62, 0.4, 1.25, 1.36], [-0.5, 2.3, 1, 1.4], [0.5, 4.1, 0.95, 1.4], [-0.72, 5.2, 0.8, 1.34]].map(([y, a, size, height]) => ({ kind: 'cloud', colours: [], up: at(y, a), size, turn: 0, height })));
    return mesh(c.corners, c.ids, [3, 3, 3]);
  }
  function cover(image) {
    if (covers.has(image)) return covers.get(image);
    if (covers.size > 5) { // songs go by all day long
      const [old, texture] = covers.entries().next().value;
      gl.deleteTexture(texture);
      covers.delete(old);
    }
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    const sharp = gl.getExtension('EXT_texture_filter_anisotropic');
    if (sharp) gl.texParameterf(gl.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    covers.set(image, t);
    return t;
  }

  function disc(inner) {
    if (records.has(inner)) return records.get(inner);
    const o = lathe(outline(inner, 1.85, 0.03), 128), made = mesh(pairs(o), new Uint32Array(o.ids), [3, 3]);
    records.set(inner, made);
    return made;
  }

  /** One planet, `size` pixels square. `reach` is how many radii it shows from the middle to the
      side. False when the browser has taken the graphics card back: nothing is drawn any more. */
  function paint(context, size, { name, world, image, reach, spin = 0, lean = 0.19, turn = 0 }) {
    if (gl.isContextLost()) return false;
    if (canvas.width < size) canvas.width = canvas.height = size;
    gl.viewport(0, 0, size, size);
    gl.enable(gl.DEPTH_TEST);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const tip = [cos(0.305), sin(0.305)], roll = [cos(lean), sin(lean)]; // the ring lies a little flatter than the ground below it
    const axis = [-roll[1] * tip[0], roll[0] * tip[0], tip[1]];
    const use = ({ p: own, set }, angle) => {
      gl.useProgram(own);
      gl.uniform1f(set('reach'), reach);
      gl.uniform2f(set('pitch'), cos(PITCH), sin(PITCH));
      gl.uniform3fv(set('axis'), axis);
      gl.uniform1f(set('ringed'), image ? 1 : 0);
      if (angle !== undefined) gl.uniform2f(set('spin'), cos(angle), sin(angle));
    };
    if (world) {
      const p = planet(name, world);
      use(land, spin);
      for (const [k, c] of p.colours) gl.uniform3fv(land.set(k), c);
      draw(p.ground);
      use(toys, spin);
      draw(p.toys);
    }
    if (world && image) {
      gl.uniform2f(toys.set('spin'), cos(spin * 1.7), sin(spin * 1.7));
      draw((clouds ??= sky()));
    }
    if (image) {
      use(record);
      gl.uniformMatrix3fv(record.set('lean'), false, [roll[0], roll[1], 0, ...axis, roll[1] * tip[1], -roll[0] * tip[1], tip[0]]);
      gl.uniform2f(record.set('turn'), cos(turn), sin(turn));
      gl.uniform1f(record.set('alone'), world ? 0 : 1);
      gl.bindTexture(gl.TEXTURE_2D, cover(image));
      draw(disc(world ? 1.3135 : 0.13));
    }
    context.clearRect(0, 0, size, size);
    context.drawImage(canvas, 0, canvas.height - size, size, size, 0, 0, size, size);
    return true;
  }
  return paint;
}
