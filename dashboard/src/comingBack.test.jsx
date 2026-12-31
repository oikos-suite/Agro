import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { installFakeServer } from './test/fakeServer.js';
import { stubDialogs } from './test/dialogs.js';

/** What this page takes from its own address, which anyone can write, and where it goes by itself. */

const MINE = 'my-own-token-0123456789';
const THEIRS = 'another-token-0123456789';
const SESSION = '/api/v1/oidc/session';

beforeEach(() => vi.resetModules());
afterEach(() => {
  cleanup();
  sessionStorage.clear();
  window.history.replaceState(null, '', '/');
});
stubDialogs();

const held = () => localStorage.getItem('agro.token');

async function open(hash, rest = {}) {
  const server = installFakeServer({
    graphql: { me: { username: 'kolb', role: 'member' }, signOut: true },
    rest: { '/api/v1/oidc/config': { body: { enabled: true, displayName: 'Authelia' } }, ...rest }
  });
  localStorage.setItem('agro.token', MINE);
  window.history.replaceState(null, '', `/${hash}`);
  const { default: App } = await import('./App.jsx');
  render(<App />);
  return server;
}

describe('the session', () => {
  it('never comes from the address', async () => {
    await open(`#token=${THEIRS}&username=somebody`);
    expect(await screen.findByRole('button', { name: /Social/ })).toBeTruthy();
    expect(held()).toBe(MINE);
  });

  it('nor from what was kept to come back to', async () => {
    sessionStorage.setItem('agro.back', `#token=${THEIRS}`);
    await open('#confirmed');
    expect(await screen.findByRole('button', { name: /Social/ })).toBeTruthy();
    expect(held()).toBe(MINE);
    expect(window.location.hash).toBe('');
  });

  it('is asked for after single sign-on, and ends the one before', async () => {
    const server = await open('#sso', { [SESSION]: { body: { username: 'kolb', role: 'member', token: THEIRS } } });
    await waitFor(() => expect(held()).toBe(THEIRS));
    await waitFor(() => expect(server.asked('signOut')).toBe(true));
    expect(server.calls.find((call) => /signOut/.test(call.query)).token).toBe(`Bearer ${MINE}`);
    expect(window.location.hash).toBe('');
    // Straight in: the page is not loaded a second time.
    expect(await screen.findByRole('button', { name: /Social/ })).toBeTruthy();
    expect(server.calls.at(-1).token).toBe(`Bearer ${THEIRS}`);
  });

  it('stays as it was when nobody had just signed in', async () => {
    const server = await open('#sso', { [SESSION]: { status: 400, body: { error: 'please try again' } } });
    expect((await screen.findByRole('alert')).textContent).toMatch(/please try again/);
    expect(held()).toBe(MINE);
    expect(server.asked('signOut')).toBe(false);
  });

  it('is not there when single sign-on was refused, and the page says why', async () => {
    const server = await open('#ssoError=waiting%20for%20approval');
    expect((await screen.findByRole('alert')).textContent).toMatch(/waiting for approval/);
    expect(server.fetched(SESSION)).toBe(false);
  });
});

describe('leaving to use the passkey', () => {
  const back = async (hash) => {
    vi.doMock('./leave.js', () => ({ leaveFor: vi.fn(), opensWanda: () => false }));
    window.history.replaceState(null, '', `/${hash}`);
    const { consumeKolbxyzFragment, leaveToConfirm } = await import('./kolbxyz.js');
    leaveToConfirm();
    const kept = sessionStorage.getItem('agro.back');
    window.history.replaceState(null, '', '/#confirmed');
    expect(consumeKolbxyzFragment()).toEqual({ came: 'confirmed' });
    vi.doUnmock('./leave.js');
    return { kept, at: window.location.hash };
  };

  it.each(['#/management/people', '#/library/album/Caf%C3%A9%20(live)', '#/'])('comes back to %s', async (page) => {
    expect((await back(page)).at).toBe(page);
  });

  it.each(['#token=abc', '#setup=abc', '#/x?y=<b>', `#/${'x'.repeat(600)}`, ''])('keeps nothing of %s', async (other) => {
    expect(await back(other)).toEqual({ kept: '', at: '' });
  });
});

describe('the ways out of this page', () => {
  const quiet = vi.spyOn(console, 'error').mockImplementation(() => {});
  afterEach(() => quiet.mockClear());

  it.each([
    '/api/v1/kolbxyz/confirm',
    '/api/v1/kolbxyz/link',
    '/api/v1/kolbxyz/start?device=Firefox%20on%20Linux',
    'wanda://agro?code=Ab_9-z&state=s-1',
    'wanda://agro?error=cancelled&state=s-1'
  ])('lead to %s', async (address) => {
    const { leaveFor } = await import('./leave.js');
    expect(() => leaveFor(address)).not.toThrow();
  });

  it.each([
    'https://example.com/',
    '//example.com/api/v1/kolbxyz/confirm',
    '/api/v1/kolbxyz/../../../elsewhere',
    '/api/v1/kolbxyz/confirm?token=abc',
    'javascript:alert(1)',
    'wanda://agro?code=a&state=b\nhttps://example.com',
    'wanda://playlist?agro=1',
    undefined
  ])('do not lead to %s', async (address) => {
    const { leaveFor } = await import('./leave.js');
    expect(() => leaveFor(address)).toThrow('does not lead there');
  });
});
