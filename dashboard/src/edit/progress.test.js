import { describe, expect, it } from 'vitest';
import { currentStep, failure, summary } from './progress.js';

const move = (done) => ({ change: { kind: 'move' }, done });
const tags = (done) => ({ change: { kind: 'tags' }, done });

describe('the Apply steps', () => {
  it('follow the journal from moves to the last rescan', () => {
    expect(currentStep([])).toBe(0);
    expect(currentStep([null])).toBe(0);
    expect(currentStep([{ state: 'applying', changes: [move(false), tags(false)] }])).toBe(1);
    expect(currentStep([{ state: 'applying', changes: [move(true), tags(false)] }])).toBe(2);
    expect(currentStep([{ state: 'applying', changes: [move(true), tags(true), tags(false)] }])).toBe(3);
    expect(currentStep([{ state: 'applying', changes: [move(true), tags(true)] }])).toBe(4);
    expect(currentStep([{ state: 'applied', changes: [move(true), tags(true)] }])).toBe(5);
  });

  it('wait on a cover batch that has not started yet', () => {
    const first = { state: 'applied', changes: [tags(true)] };
    expect(currentStep([first, null])).toBe(3);
    expect(currentStep([first, { state: 'applied', changes: [] }])).toBe(5);
  });

  it('say why a batch stopped', () => {
    expect(failure([{ state: 'failed', note: 'a.flac was changed by something else since' }])).toMatch(/changed/);
    expect(failure([{ state: 'applied' }])).toBe('');
  });

  it('sum a preview up', () => {
    expect(summary([{ kind: 'tags' }, { kind: 'tags' }, { kind: 'move' }], true)).toBe('2 files retagged · 1 file moved · new cover');
  });
});
