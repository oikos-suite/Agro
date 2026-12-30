import { statSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { COATS, PLANETS, danceOf, lookOf, pictureOf, sleepOf, stepsOf } from './look.js';

const seen = (name) => {
  const { animal, coat, planet } = lookOf(name);
  return `${animal} ${coat} on ${planet.name}`;
};

describe('lookOf', () => {
  // Fixed on purpose: the kolbxyz account draws the same animal from the same name.
  it('always draws a name as the same animal, in the same coat, on the same planet', () => {
    expect(seen('kolb')).toBe('raccoon 0 on lagoon');
    expect(seen('nova')).toBe('fox 0 on autumn');
    expect(seen('otis')).toBe('penguin 1 on meadow');
  });

  it('does not mind capitals, spaces around it, or no name at all', () => {
    expect(seen(' Kolb ')).toBe(seen('kolb'));
    expect(seen(undefined)).toBe(seen(''));
  });

  it('throws every coat of every animal, and has the pictures for all of them', () => {
    const drawn = new Set();
    for (let i = 0; i < 2000; i++) for (const pose of ['face', 'listen', 'dance']) {
      const look = lookOf(`user${i}`);
      drawn.add(pictureOf(look, pose)).add(danceOf(look)).add(stepsOf(look)).add(sleepOf(look));
    }
    const coats = Object.values(COATS).reduce((sum, count) => sum + count, 0);
    expect(drawn.size).toBe(coats * 6);
    const files = [...drawn, '/friends/dance-horse.webp', '/friends/dance-horse.avif', ...PLANETS.map(({ name }) => `/planets/${name}.webp`)];
    expect(files.filter((file) => !statSync(`public${file}`, { throwIfNoEntry: false })?.size)).toEqual([]);
  });
});
