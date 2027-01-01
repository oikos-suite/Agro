import { describe, expect, it } from 'vitest';
import { formatDuration } from './api.js';

describe('a duration', () => {
  it.each([
    [0, '0:00'],
    [7, '0:07'],
    [61.9, '1:01'],
    ['185', '3:05'],
    [3600, '60:00']
  ])('of %s seconds reads %s', (seconds, text) => expect(formatDuration(seconds)).toBe(text));

  it.each([undefined, null, NaN, Infinity, -3, 'soon'])('that is %s reads 0:00', (seconds) => {
    expect(formatDuration(seconds)).toBe('0:00');
  });
});
