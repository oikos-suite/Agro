import { existsSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { PLANETS, lookOf } from './look.js';

const seen = (name) => {
  const { animal, planet } = lookOf(name);
  return `${animal} on ${planet.name}`;
};

describe('lookOf', () => {
  // Fixed on purpose: the kolbxyz account draws the same animal from the same name.
  it('always draws a name as the same animal on the same planet', () => {
    expect(seen('kolb')).toBe('raccoon on lagoon');
    expect(seen('nova')).toBe('fox on autumn');
    expect(seen('otis')).toBe('penguin on meadow');
  });

  it('does not mind capitals, spaces around it, or no name at all', () => {
    expect(seen(' Kolb ')).toBe(seen('kolb'));
    expect(seen(undefined)).toBe(seen(''));
  });

  it('has the pictures for every animal and planet it can throw', () => {
    const missing = [];
    const animals = new Set(Array.from({ length: 400 }, (_, i) => lookOf(`user${i}`).animal));
    expect(animals.size).toBe(10);
    for (const animal of [...animals, 'horse']) {
      for (const pose of ['face', 'listen', 'dance']) {
        if (!existsSync(`public/friends/${pose}-${animal}.webp`)) missing.push(`${pose}-${animal}`);
      }
    }
    for (const { name } of PLANETS) if (!existsSync(`public/planets/${name}.webp`)) missing.push(name);
    expect(missing).toEqual([]);
  });
});
