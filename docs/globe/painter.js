// Draws planets, one after the other, on a single hidden canvas, and copies each to its place on
// the page: a page may show many planets, but a browser only allows a few of these canvases.
// A picture with a cover and no planet is a record on its own, lying flat.
import { GROUND, RECORD, TOYS } from './light.js';
import { lathe } from './shapes.js';

const { PI, sin, cos } = Math;
const PITCH = 0.215; // seen from a little above, so that the dancer has ground to stand on
const LOW = 0.3; // and from its own ground, a little more, for depth between the feet and the horizon

/** The record's outline: a flat ring with a soft edge. */
function outline(inner, outer, half, soft = 0.018) {
  const round = (r, y, from) => [0, 1, 2, 3].map((k) => { const a = from + (k * PI) / 6; return [r + soft * cos(a), y + soft * sin(a)]; });
  const points = [...round(outer - soft, soft - half, -PI / 2), ...round(outer - soft, half - soft, 0), ...round(inner + soft, half - soft, PI / 2), ...round(inner + soft, soft - half, PI)];
  return [...points, points[0]];
}

/** `onMade` hears when there is something new to draw. Null where the browser cannot draw in 3D. */
export function painter(onMade) {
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
    gl.linkProgram(p); // in the background, for as long as nobody asks how it went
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

  let proven = false;
  const shapes = new Map(), covers = new Map(), records = new Map();

  /** A planet by its name, or the clouds: null while it is being worked out. */
  function shape(name) {
    if (shapes.has(name)) return shapes.get(name);
    shapes.set(name, null);
    const maker = new Worker(new URL('./maker.js', import.meta.url), { type: 'module' });
    maker.addEventListener('message', ({ data: { colours, parts } }) => {
      shapes.set(name, { colours, parts: parts.map(({ corners, ids }) => mesh(corners, ids, [3, 3, 3])) });
      onMade();
    });
    maker.postMessage(name);
    return null;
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

  function prove() {
    for (const { p } of [toys, land, record]) if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) || 'The planets cannot be drawn here');
    return true;
  }

  /** The ground of a `planet`, as seen by whoever stands on it: `wide` by `tall` pixels, the top of a
      globe of that `radius` standing `sky` pixels down. `hour` is the colour of its light. */
  function horizon(context, { wide, tall, planet, radius, sky, hour }) {
    const top = shape(`${planet}:top`);
    if (!top || gl.isContextLost()) return false;
    proven ||= prove();
    const side = Math.max(wide, tall);
    clean(wide, tall);
    gl.viewport((wide - side) / 2, tall - side, side, side);
    for (const [{ p: own, set }, part] of [[land, 0], [toys, 1]]) {
      gl.useProgram(own);
      gl.uniform1f(set('reach'), side / 2 / radius);
      gl.uniform1f(set('lift'), 1 - (2 * (sky + radius)) / side);
      gl.uniform2f(set('pitch'), cos(LOW), sin(LOW));
      gl.uniform3f(set('axis'), 0, 1, 0);
      gl.uniform1f(set('ringed'), 0);
      gl.uniform2f(set('spin'), 1, 0);
      gl.uniform3fv(set('hour'), hour);
      if (part === 0) for (const [k, c] of top.colours) gl.uniform3fv(set(k), c);
      draw(top.parts[part]);
    }
    copy(context, wide, tall);
    return true;
  }
  function clean(wide, tall) {
    if (canvas.width < wide) canvas.width = wide;
    if (canvas.height < tall) canvas.height = tall;
    gl.enable(gl.DEPTH_TEST);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  }
  function copy(context, wide, tall) {
    context.clearRect(0, 0, wide, tall);
    context.drawImage(canvas, 0, canvas.height - tall, wide, tall, 0, 0, wide, tall);
  }

  /** One `planet`, `size` pixels square, or the record alone. `reach` is how many radii it shows from the
      middle to the side. False, and nothing drawn, while the planet is being worked out and once the
      browser has taken the graphics card back. */
  function paint(context, size, { planet, image, reach, spin = 0, lean = 0.19, turn = 0 }) {
    const globe = planet ? shape(planet) : undefined, clouds = planet && image ? shape('clouds') : undefined;
    if (globe === null || clouds === null || gl.isContextLost()) return false;
    proven ||= prove();
    clean(size, size);
    gl.viewport(0, 0, size, size);
    const tip = [cos(0.305), sin(0.305)], roll = [cos(lean), sin(lean)]; // the ring lies a little flatter than the ground below it
    const axis = [-roll[1] * tip[0], roll[0] * tip[0], tip[1]];
    const use = ({ p: own, set }, angle) => {
      gl.useProgram(own);
      gl.uniform1f(set('reach'), reach);
      gl.uniform1f(set('lift'), 0);
      gl.uniform3f(set('hour'), 1, 1, 1);
      gl.uniform2f(set('pitch'), cos(PITCH), sin(PITCH));
      gl.uniform3fv(set('axis'), axis);
      gl.uniform1f(set('ringed'), image ? 1 : 0);
      if (angle !== undefined) gl.uniform2f(set('spin'), cos(angle), sin(angle));
    };
    if (globe) {
      use(land, spin);
      for (const [k, c] of globe.colours) gl.uniform3fv(land.set(k), c);
      draw(globe.parts[0]);
      use(toys, spin);
      draw(globe.parts[1]);
    }
    if (clouds) {
      gl.uniform2f(toys.set('spin'), cos(spin * 1.7), sin(spin * 1.7));
      draw(clouds.parts[0]);
    }
    if (image) {
      use(record);
      gl.uniformMatrix3fv(record.set('lean'), false, [roll[0], roll[1], 0, ...axis, roll[1] * tip[1], -roll[0] * tip[1], tip[0]]);
      gl.uniform2f(record.set('turn'), cos(turn), sin(turn));
      gl.uniform1f(record.set('alone'), planet ? 0 : 1);
      gl.bindTexture(gl.TEXTURE_2D, cover(image));
      draw(disc(planet ? 1.3135 : 0.13));
    }
    copy(context, size, size);
    return true;
  }
  return { paint, horizon };
}
