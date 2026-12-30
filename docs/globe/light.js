// What the graphics card runs: soft light from everywhere, one sun from the upper left, the shadow
// the ring throws on the globe and the one the globe throws on the ring.

const SPACE = `#version 300 es
precision highp float;
uniform float reach, lift;
uniform vec2 pitch;
vec3 seen(vec3 v) { return vec3(v.x, v.y * pitch.x - v.z * pitch.y, v.y * pitch.y + v.z * pitch.x); }
vec4 placed(vec3 v) { float w = 11. - v.z; return vec4(v.x * 11. / reach, v.y * 11. / reach + lift * w, -v.z / 2.6 * w, w); }
`;
const LIGHT = `#version 300 es
precision highp float;
uniform vec3 axis;
uniform float ringed;
uniform vec3 hour; // white by day
const vec3 SUN = vec3(-.4159, .5759, .7038);
out vec4 colour;
float shaded(vec3 v) { // on the way to the sun, is the record there?
  float t = -dot(v, axis) / dot(SUN, axis), r = length(v + t * SUN);
  return 1. - ringed * step(0., t) * smoothstep(1.24, 1.4, r) * (1. - smoothstep(1.74, 1.92, r));
}
void lit(vec3 hue, vec3 n, float sun, float open) {
  vec3 air = mix(vec3(.5, .4, .74), vec3(.8, .76, .7), n.y * .5 + .5) * .92;
  float rim = pow(1. - max(n.z, 0.), 3.) * .16;
  vec3 c = hue * open * (air + rim + vec3(.72, .65, .55) * max(dot(n, SUN), 0.) * sun);
  c *= hour;
  colour = vec4(mix(c * 12.92, 1.055 * pow(max(c, 0.), vec3(1. / 2.4)) - .055, step(.0031308, c)), 1.);
}
`;
const TURNED = `
uniform vec2 spin;
vec3 spun(vec3 v) { return seen(vec3(v.x * spin.x + v.z * spin.y, v.y, v.z * spin.x - v.x * spin.y)); }
`;

export const TOYS = [`${SPACE}${TURNED}
layout(location = 0) in vec3 at; layout(location = 1) in vec3 up; layout(location = 2) in vec3 hue;
out vec3 v, n, c;
void main() { v = spun(at); n = spun(up); c = hue; gl_Position = placed(v); }`, `${LIGHT}
in vec3 v, n, c;
void main() {
  bool lamp = c.r > 5.;
  lit(lamp ? c - 10. : c, normalize(n), shaded(v), 1.);
  if (lamp) colour.rgb = mix(vec3(1., .84, .45), colour.rgb, smoothstep(.2, .8, hour.r));
}`];

// Bands of colour by distance from the coast, crisp at any size, and a light top on the hills.
export const GROUND = [`${SPACE}${TURNED}
layout(location = 0) in vec3 at; layout(location = 1) in vec3 up; layout(location = 2) in vec3 land;
out vec3 v, n, l;
void main() { v = spun(at); n = spun(up); l = land; gl_Position = placed(v); }`, `${LIGHT}
uniform vec3 sea, sand, grass, high, top;
in vec3 v, n, l;
float over(float at) { float w = max(fwidth(l.x), 1e-5); return smoothstep(at - w, at + w, l.x); }
void main() {
  vec3 white = vec3(1.), c = mix(sea, mix(sea, white, .09), over(-.115));
  c = mix(c, mix(sea, white, .26), over(-.052));
  c = mix(c, white, over(-.012));
  c = mix(c, sand, over(-.002));
  c = mix(c, mix(mix(grass, high, .45), grass, smoothstep(.037, .1, l.x)), over(.034));
  c = mix(c, top, smoothstep(.05, .125, l.y));
  vec3 way = normalize(n);
  float glint = pow(max(dot(way, normalize(SUN + vec3(0., 0., 1.))), 0.), 60.) * (1. - over(-.012)) * .3;
  lit(c + glint, way, shaded(v), l.z);
}`];

// The record: the cover on its face, a shade deeper on its edge. The light and the gaps between
// songs stay where they are while the cover turns.
export const RECORD = [`${SPACE}
uniform mat3 lean;
layout(location = 0) in vec3 at; layout(location = 1) in vec3 up;
out vec3 v, n, flat_, face;
void main() { v = lean * at; n = lean * up; flat_ = at; face = up; gl_Position = placed(v); }`, `${LIGHT}
uniform sampler2D cover;
uniform vec2 turn;
uniform float alone;
in vec3 v, n, flat_, face;
float near_(float a, float b, float w) { return 1. - smoothstep(w * .4, w, abs(a - b)); }
void main() {
  vec2 p = flat_.xz;
  float r = length(p) / 1.85, b = dot(v, SUN), d = sqrt(max(dot(v, v) - b * b, 0.));
  vec2 uv = vec2(p.x * turn.x - p.y * turn.y, p.x * turn.y + p.y * turn.x) / 3.7 + .5;
  vec3 c = pow(texture(cover, uv).rgb, vec3(2.2));
  float up = smoothstep(.5, .95, face.y), fine = fwidth(r) + .004;
  c = mix(mix(c, vec3(.045, .012, .16), .38), c, up);
  c = mix(c, vec3(1.), up * .3 * (near_(r, .786, fine) + near_(r, .862, fine)) + up * .35 * near_(r, .984, fine * 2.));
  vec2 way = normalize(p);
  float sheen = pow(max(dot(way, vec2(-.72, -.69)), 0.), 14.) * .6 + pow(max(dot(way, vec2(.68, .73)), 0.), 12.) * .45;
  c = mix(c, vec3(1.), up * sheen);
  float sun = b < 0. && alone == 0. ? smoothstep(.9, 1.08, d) : 1.;
  lit(c, normalize(n), sun, 1.);
}`];
