import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import App from '../App.jsx';
import { stubDialogs } from '../test/dialogs.js';
import { installFakeServer } from '../test/fakeServer.js';
import { HOUSE, HOUSE_REST } from '../test/house.js';
import { FRENCH } from './french/index.js';
import { setLanguage } from './tr.js';

stubDialogs();

/** A text with words of its own: “{0}h” says nothing about the language it is in. */
const worded = (text) => /\p{L}{2}/u.test(text.replace(/\{\d\}/g, ' '));
/** Each text of one language as a pattern of what it comes to once filled, without its marks. */
const patterns = (texts) =>
  texts.filter(worded).map((text) => new RegExp(`^${text.replace(/<\/?\w+>/g, '').replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/\{\d\}/g, '.+')}$`));
const counted = (said) => (typeof said === 'string' ? [said] : Object.values(said));
const differing = Object.entries(FRENCH).filter(([english, french]) => !counted(french).includes(english));
const IN_ENGLISH = patterns(differing.map(([english]) => english));
const IN_FRENCH = patterns(differing.flatMap(([, french]) => counted(french)));

/** Everything the page says: its texts, and what it says to who hovers, types or listens. */
function words() {
  const found = [];
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (texts.nextNode()) found.push(texts.currentNode.data.trim());
  for (const element of document.querySelectorAll('[title], [aria-label], [placeholder]')) {
    for (const name of ['title', 'aria-label', 'placeholder']) found.push(element.getAttribute(name));
  }
  return [...new Set(found.filter(Boolean))];
}
/** What is said in one language only: “{0} on {1}” would fit much of the other. */
const only = (known, other) =>
  words().filter((word) => known.some((pattern) => pattern.test(word)) && !other.some((pattern) => pattern.test(word)));

const speaking = (account) => installFakeServer({
  graphql: { ...HOUSE, kolbxyzSignIn: { enabled: false, linkedTo: null, language: account } },
  rest: HOUSE_REST
});

beforeEach(() => setLanguage('fr'));
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  setLanguage('en');
  window.location.hash = '';
});

/** An address, and something of its own that shows it has loaded. */
const PAGES = [
  ['social', 'L’hymne du mois'],
  ['library', 'List mine'],
  ['library/browse', 'Ebb'],
  ['library/tidy', 'Tidewater'],
  ['library/playlist/mine', 'Low Water'],
  ['library/album/al1', 'Low Water'],
  ['stats', '812'],
  ['stats/year', 'Low Water'],
  ['stats/everyone', 'Flood'],
  ['devices', 'Attic'],
  ['settings', 'Ebb'],
  ['management', 'PLUM-9F3K'],
  ['management/features', 'Jams']
];

describe('every page', () => {
  it.each(PAGES)('#/%s is in French from end to end, and in English once that is chosen', async (address, shown) => {
    speaking('fr');
    window.location.hash = `#/${address}`;
    render(<App />);
    await waitFor(() => expect(words().join('\n')).toContain(shown));
    expect(words()).toEqual(expect.arrayContaining(['Musique', 'Réglages']));
    expect(only(IN_ENGLISH, IN_FRENCH)).toEqual([]);

    speaking('en');
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'English', hidden: true })));
    expect(words()).toEqual(expect.arrayContaining(['Library', 'Settings']));
    expect(only(IN_FRENCH, IN_ENGLISH)).toEqual([]);
  });
});
