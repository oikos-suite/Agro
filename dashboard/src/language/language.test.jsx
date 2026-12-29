import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { stubDialogs } from '../test/dialogs.js';
import { installFakeServer } from '../test/fakeServer.js';

stubDialogs();

/** A page opened anew: the language is read once, as the files that speak it are. */
async function open({ account = null, choose = () => true, signedIn = true } = {}) {
  const server = installFakeServer({
    graphql: {
      me: { username: 'kolb', role: 'member' },
      kolbxyzSignIn: () => ({ enabled: true, linkedTo: 'Kolb', language: account }),
      chooseLanguage: ({ language }) => choose(language)
    },
    rest: {
      '/api/v1/setup-status': { body: { needsSetup: false } },
      '/api/v1/kolbxyz/config': { body: { enabled: true, account: 'https://account.example' } },
      '/api/v1/oidc/config': { body: { enabled: false } }
    }
  });
  if (!signedIn) localStorage.removeItem('agro.token');
  vi.resetModules();
  const [{ default: App }, spoken] = [await import('../App.jsx'), await import('./language.js')];
  render(<App />);
  return { server, ...spoken };
}
const chosen = (server) => server.calls.filter((call) => /chooseLanguage/.test(call.query)).map((call) => call.variables.language);
const page = (name) => screen.findByRole('button', { name, hidden: true });
const pick = (name) => fireEvent.click(screen.getByRole('button', { name, hidden: true }));
const browserAsksFor = (...languages) => vi.spyOn(navigator, 'languages', 'get').mockReturnValue(languages);

beforeEach(() => {
  window.location.hash = '';
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  document.documentElement.lang = 'en';
});

describe('the language of somebody signed in', () => {
  it('is that of their account, whatever this browser asks for', async () => {
    await open({ account: 'fr' });
    expect(await page('Musique')).toBeTruthy();
    expect(document.documentElement.lang).toBe('fr');
  });

  it('stays the browser’s while the account has none', async () => {
    browserAsksFor('de-DE', 'fr-CA', 'en');
    const { server } = await open();
    expect(await page('Musique')).toBeTruthy();
    await waitFor(() => expect(server.asked('activeNodes')).toBe(true));
    expect(chosen(server)).toEqual([]);
  });

  it('changes at once, everywhere on the page, and is told to the account', async () => {
    const { server } = await open({ account: 'en' });
    await page('Library');
    pick('Français');
    expect(await page('Musique')).toBeTruthy();
    expect(screen.getByText('La même dans tous les services kolbxyz.')).toBeTruthy();
    await waitFor(() => expect(chosen(server)).toEqual(['fr']));
  });

  it('goes back to what it was when the account cannot be told', async () => {
    const refusal = 'The kolbxyz account does not answer, so nothing has changed. Try again.';
    await open({ account: 'en', choose: () => ({ errors: [{ message: refusal }] }) });
    await page('Library');
    pick('Français');
    expect(await screen.findByText(refusal)).toBeTruthy();
    expect(await page('Library')).toBeTruthy();
    expect(localStorage.getItem('agro.language')).toBe('en');
  });

  it('is not undone by an answer asked for before the choice', async () => {
    const { beforeAsking, choose, follow } = await open({ account: 'fr' });
    await page('Musique');
    const askedAt = beforeAsking();
    await choose('en');
    await follow('fr', askedAt);
    expect(document.documentElement.lang).toBe('en');
    await follow('fr', beforeAsking());
    expect(document.documentElement.lang).toBe('fr');
  });

  it('is kept when the account speaks one this page has not learnt', async () => {
    const { server } = await open({ account: 'ja' });
    expect(await page('Library')).toBeTruthy();
    await waitFor(() => expect(server.asked('activeNodes')).toBe(true));
    expect(document.documentElement.lang).toBe('en');
  });
});

describe('the language of somebody signed out', () => {
  it('is chosen in this browser, and goes along to the page they sign in on', async () => {
    const { server } = await open({ signedIn: false });
    await screen.findByText('Sign in with kolbxyz');
    pick('Français');
    const signIn = await screen.findByText('Se connecter avec kolbxyz');
    expect(signIn.closest('a').getAttribute('href')).toMatch(/&lang=fr$/);
    expect(chosen(server)).toEqual([]);
  });

  it('becomes that of an account that has none, once they are in', async () => {
    const before = await open({ signedIn: false });
    await screen.findByText('Sign in with kolbxyz');
    await before.choose('fr');
    cleanup();
    const { server } = await open();
    await waitFor(() => expect(chosen(server)).toEqual(['fr']));
    expect(localStorage.getItem('agro.language.waits')).toBeNull();
    expect(await page('Musique')).toBeTruthy();
  });

  it('gives way to that of an account that has one', async () => {
    const before = await open({ signedIn: false });
    await screen.findByText('Sign in with kolbxyz');
    await before.choose('fr');
    cleanup();
    const { server } = await open({ account: 'en' });
    expect(await page('Library')).toBeTruthy();
    await waitFor(() => expect(document.documentElement.lang).toBe('en'));
    expect(chosen(server)).toEqual([]);
  });
});

it('still changes where nothing can be stored', async () => {
  vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
    throw new Error('blocked');
  });
  const token = vi.spyOn(Storage.prototype, 'getItem').mockReturnValue(null);
  const { choose } = await import('./language.js');
  await choose('fr');
  expect(document.documentElement.lang).toBe('fr');
  token.mockRestore();
});
