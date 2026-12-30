import { describe, expect, it } from 'vitest';
import { EMPTY, accepted, acceptKind, asked, decide, isLeft, left, nextKind, revisit, takeBack } from './queue.js';

const YEARS = { kind: 'missingYear', count: 5, fixable: 3 };
const COVERS = { kind: 'missingCover', count: 2, fixable: 0 };
const fixable = (id) => ({ id, kind: 'missingYear', fix: { year: 2018 } });
const bare = (id, kind = 'missingYear') => ({ id, kind, fix: null });

describe('the queue of problems', () => {
  it('counts what is left and what waits in the review', () => {
    let queue = decide(EMPTY, fixable('a'), true);
    queue = decide(queue, fixable('b'), false);
    queue = decide(queue, bare('x'), false);
    expect(left(queue, YEARS)).toEqual({ fixes: 1, all: 2 });
    expect(accepted(queue, [YEARS, COVERS])).toBe(1);
    expect(isLeft(queue, fixable('a'))).toBe(false);
    expect(isLeft(queue, fixable('c'))).toBe(true);
  });

  it('accepts a whole kind but for what was skipped before, and leaves the ones without a fix', () => {
    const queue = acceptKind(decide(EMPTY, fixable('a'), false), 'missingYear');
    expect(left(queue, YEARS)).toEqual({ fixes: 0, all: 2 });
    expect(accepted(queue, [YEARS])).toBe(2);
    expect(isLeft(queue, fixable('c'))).toBe(false);
    expect(isLeft(queue, bare('x'))).toBe(true);
    expect(asked(queue)).toEqual({ ids: [], kinds: ['missingYear'], except: ['a'] });
  });

  it('takes back the last choice, a whole kind as one', () => {
    const one = decide(EMPTY, fixable('a'), true);
    expect(takeBack(acceptKind(one, 'missingYear'))).toEqual(one);
    expect(takeBack(one)).toEqual(EMPTY);
  });

  it('brings the skipped ones back and keeps the accepted ones', () => {
    const queue = decide(decide(EMPTY, fixable('a'), true), fixable('b'), false);
    expect(asked(revisit(queue))).toEqual({ ids: ['a'], kinds: [], except: [] });
  });

  it('goes on with the same kind while it has some, then with the next that does', () => {
    const queue = decide(decide(EMPTY, bare('m', 'missingCover'), false), bare('n', 'missingCover'), false);
    expect(nextKind(EMPTY, [YEARS, COVERS], 'missingCover')).toBe('missingCover');
    expect(nextKind(queue, [YEARS, COVERS], 'missingCover')).toBe('missingYear');
    expect(nextKind(queue, [COVERS], null)).toBe(null);
  });
});
