import { describe, expect, it, vi } from 'vitest';
import { together } from './together.js';

const reply = (body, status = 200) => new Response(JSON.stringify(body), { status, headers: { Date: 'Thu, 31 Dec 2026 17:00:00 GMT' } });
/** A server that answers each question with itself. */
const echo = () => vi.fn(async (asked) => reply(asked));
const read = async (answer) => (await answer).json();

describe('questions asked in the same moment', () => {
  it('leave as one request, and each reads its own answer', async () => {
    const send = echo();
    const ask = together(send);
    expect(await Promise.all(['a', 'b', 'c'].map((it) => read(ask(it))))).toEqual(['a', 'b', 'c']);
    expect(send.mock.calls).toEqual([[['a', 'b', 'c']]]);
  });

  it('keep what the answer said of itself', async () => {
    const ask = together(async (asked) => reply(asked, 429));
    const [first, second] = await Promise.all([ask('a'), ask('b')]);
    expect([first.status, second.headers.get('Date')]).toEqual([429, 'Thu, 31 Dec 2026 17:00:00 GMT']);
  });

  it('leave eight at a time, which is what the server takes', async () => {
    const send = echo();
    const ask = together(send);
    const all = Array.from({ length: 9 }, (_, index) => index);
    expect(await Promise.all(all.map((it) => read(ask(it))))).toEqual(all);
    expect(send.mock.calls.map(([asked]) => asked)).toEqual([all.slice(0, 8), 8]);
  });

  it('are all told when none could be asked', async () => {
    const ask = together(async () => { throw new Error('offline'); });
    const answers = await Promise.allSettled([ask('a'), ask('b')]);
    expect(answers.map(({ reason }) => reason.message)).toEqual(['offline', 'offline']);
  });

  it('are all given a refusal of the whole', async () => {
    const ask = together(async () => reply({ errors: [{ message: 'too many' }] }));
    const answers = await Promise.all([read(ask('a')), read(ask('b'))]);
    expect(answers.map(({ errors }) => errors[0].message)).toEqual(['too many', 'too many']);
  });
});

it('a question asked alone, or later, goes alone', async () => {
  const send = echo();
  const ask = together(send);
  expect(await read(ask('a'))).toBe('a');
  expect(await read(ask('b'))).toBe('b');
  expect(send.mock.calls).toEqual([['a'], ['b']]);
});
