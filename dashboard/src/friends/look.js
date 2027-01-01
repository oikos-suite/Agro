/**
 * How a person is drawn: an animal, its coat, and the planet it lives on. They choose it on their
 * kolbxyz account (`lookFrom`). Without one the username alone decides (`lookOf`), with the same
 * throws as the account makes for someone who has not chosen.
 */

/** Each animal and how many coats it has. Coats are numbered from 0, as on the account. */
export const COATS = { fox: 3, cat: 3, bear: 3, bunny: 3, frog: 3, panda: 2, pig: 2, penguin: 3, raccoon: 2, chick: 3 };
const ANIMALS = Object.keys(COATS);

/** Each planet's own colours: `leaf` for what is the person's own on a page, and `page`, pale, for the
    sky of their home and the whole page in the "colour" theme. */
export const PLANETS = [
  { name: 'meadow', leaf: '#4aa65f', page: '#cdeefa' },
  { name: 'blossom', leaf: '#e5668a', page: '#ffe1e4' },
  { name: 'autumn', leaf: '#df7a35', page: '#ffecc4' },
  { name: 'snow', leaf: '#4f8fd6', page: '#dbe9fd' },
  { name: 'lavender', leaf: '#8468d8', page: '#e7defc' },
  { name: 'lagoon', leaf: '#22987f', page: '#cff4e4' }
];

/** A small seeded generator: the same text always gives the same throws. */
function dice(text) {
  let h = 2166136261;
  for (const c of text.toLowerCase()) h = Math.imul(h ^ c.codePointAt(0), 16777619);
  return () => {
    h += 0x6d2b79f5; // (what follows only looks at its last 32 bits)
    let t = Math.imul(h ^ (h >>> 15), 1 | h);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function lookOf(username) {
  const name = (username || '').trim();
  const own = dice(`${name} lives here`);
  const animal = ANIMALS[Math.floor(own() * ANIMALS.length)];
  return {
    animal,
    coat: Math.floor(own() * 3) % COATS[animal],
    planet: PLANETS[Math.floor(dice(name)() * PLANETS.length)]
  };
}

/**
 * The look an account sends. It may be newer than this dashboard: an animal without pictures here
 * comes with its own, an unknown coat is the first, an unknown planet still gives its colour.
 */
export function lookFrom({ animal, coat, planet, colour, picture }) {
  return {
    animal,
    coat: coat < COATS[animal] ? coat : 0,
    picture: animal in COATS ? '' : picture,
    planet: PLANETS.find((one) => one.name === planet) ?? { ...PLANETS[0], page: colour }
  };
}

/** Their picture: `face`, `listen` (the face in headphones) or `dance` (all of them, dancing). */
export function pictureOf({ animal, coat, picture }, pose) {
  return picture || `/friends/${pose}-${animal}-${coat}.webp`;
}

/** The same animal really dancing: 24 poses in one sheet, 6 by 4. Empty for one that only has a still picture. */
export function danceOf({ animal, coat, picture }) {
  return picture ? '' : `/friends/dance-${animal}-${coat}.avif`;
}

/** The same dance, each pose half as large, for the friends on the home: a third of the bytes to fetch and to unpack. */
export function stepsOf({ animal, coat, picture }) {
  return picture ? '' : `/friends/steps-${animal}-${coat}.avif`;
}

/** The same animal asleep on its belly. Empty for one that only has its account's picture. */
export function sleepOf({ animal, coat, picture }) {
  return picture ? '' : `/friends/sleep-${animal}-${coat}.webp`;
}
