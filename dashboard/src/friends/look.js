/**
 * Who a username is drawn as: an animal, and the planet it lives on. The same throws as the
 * kolbxyz account makes, so one name is the same animal in both places.
 * Nothing is stored and nothing is fetched: the name alone decides.
 */
const ANIMALS = ['fox', 'cat', 'bear', 'bunny', 'frog', 'panda', 'pig', 'penguin', 'raccoon', 'chick'];

/** Each planet's own colour, which is also the page's in the "colour" theme. */
export const PLANETS = [
  { name: 'meadow', page: '#cdeefa' },
  { name: 'blossom', page: '#ffe1e4' },
  { name: 'autumn', page: '#ffecc4' },
  { name: 'snow', page: '#dbe9fd' },
  { name: 'lavender', page: '#e7defc' },
  { name: 'lagoon', page: '#cff4e4' }
];

/** A small seeded generator: the same text always gives the same throws. */
function dice(text) {
  let h = 2166136261;
  for (const c of text.toLowerCase()) h = Math.imul(h ^ c.codePointAt(0), 16777619);
  return () => {
    h = (h + 0x6d2b79f5) | 0;
    let t = Math.imul(h ^ (h >>> 15), 1 | h);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function lookOf(username) {
  const name = (username || '').trim();
  return {
    animal: ANIMALS[Math.floor(dice(`${name} lives here`)() * ANIMALS.length)],
    planet: PLANETS[Math.floor(dice(name)() * PLANETS.length)]
  };
}
