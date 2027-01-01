import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { installFakeServer } from './test/fakeServer.js';
import { getToken } from './api.js';
import { lookOf } from './friends/look.js';
import App from './App.jsx';

const playbackHandoff = {
  trackTitle: 'Slow Tide', artistName: 'Marlow Quay', albumName: 'Low Water', artworkUrl: '',
  positionMs: 1000, durationMs: 180000, isPlaying: true, updatedAt: new Date().toISOString(), deviceId: 'd1', encryptedPayload: null
};
const activeNodes = [{ deviceId: 'd1', clientType: 'wanda', petname: 'Pocket', isOnline: true, lanAddress: null, currentTrack: null }];
const serve = (role = 'member', state = { playbackHandoff, activeNodes }) => installFakeServer({
  graphql: { me: { username: 'kolb', role }, ...state },
  rest: {
    '/api/v1/setup-status': { body: { needsSetup: false } },
    '/api/v1/oidc/config': { body: { enabled: false } }
  }
});
const pages = () => within(screen.getByRole('navigation', { name: 'Pages' }));
const go = (name) => fireEvent.click(pages().getByRole('button', { name }));
/** What the portrait opens. jsdom has no popovers, so it stays hidden there. */
const menu = async () => {
  const portrait = await screen.findByRole('button', { name: 'kolb: settings and more' });
  return within(document.getElementById(portrait.getAttribute('popovertarget')));
};
const behind = async (name) => (await menu()).findByRole('button', { name, hidden: true });

beforeEach(() => {
  window.location.hash = '';
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
  document.documentElement.style.removeProperty('--tint');
});

describe('opening the dashboard', () => {
  it('asks for all of the home in one request', async () => {
    const server = serve();
    render(<App />);
    expect(await screen.findByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    expect(fetch).toHaveBeenCalledTimes(1);
    for (const field of ['activeNodes', 'playbackHandoff', 'looks', 'friends']) expect(server.asked(field)).toBe(true);
  });

  it('goes in after a passphrase without loading the page again, and with nothing of the one before', async () => {
    serve();
    render(<App />);
    fireEvent.click(await behind('Sign out'));
    const passphrase = await screen.findByLabelText('Passphrase');

    installFakeServer({
      graphql: { me: { username: 'nova', role: 'member' }, activeNodes: [] },
      rest: { '/api/v1/login': { body: { username: 'nova', role: 'member', token: 'another-token-0123456789' } } }
    });
    localStorage.clear();
    fireEvent.change(screen.getByLabelText('Username'), { target: { value: 'nova' } });
    fireEvent.change(passphrase, { target: { value: 'correct horse battery' } });
    fireEvent.click(screen.getByRole('button', { name: 'Log in' }));
    expect(await screen.findByRole('heading', { name: 'Hi, nova!' })).toBeTruthy();
    expect(screen.queryByText('Slow Tide')).toBeNull();
    expect(getToken()).toBe('another-token-0123456789');
  });
});

describe('the dashboard', () => {
  it('lets the animal sleep once a player has gone quiet without a word', async () => {
    const updatedAt = new Date(Date.now() - 6 * 60_000).toISOString();
    serve('member', { playbackHandoff: { ...playbackHandoff, updatedAt }, activeNodes });
    const { container } = render(<App />);
    expect(await screen.findByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    expect(container.querySelector('.is-playing')).toBeNull();
    await waitFor(() => expect(container.querySelector('.dancer.is-asleep')).toBeTruthy());
  });

  it('plays at home, and in the bar on every other page', async () => {
    serve();
    const { container } = render(<App />);
    expect(await screen.findByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    expect(container.querySelector('.modern-now-bar')).toBeNull();

    go('Library');
    expect(screen.getByRole('heading', { level: 1, name: 'Library' })).toBeTruthy();
    expect(container.querySelector('.modern-now-bar').textContent).toContain('Slow Tide');
    expect(container.querySelector('.scene')).toBeNull();
    expect(window.location.hash).toBe('#/library');

    fireEvent.click(screen.getByRole('button', { name: 'Agro' }));
    expect(container.querySelector('.scene')).toBeTruthy();
  });

  it('shows no bar when nothing has played', async () => {
    serve('member', { activeNodes });
    const { container } = render(<App />);
    expect(await screen.findByRole('heading', { name: 'Hi, kolb!' })).toBeTruthy();
    go('Stats');
    expect(container.querySelector('.modern-now-bar')).toBeNull();
  });

  it('takes the colours of the planet of whoever is signed in', async () => {
    serve();
    render(<App />);
    const worn = (name) => document.documentElement.style.getPropertyValue(name);
    const { page, leaf } = lookOf('kolb').planet;
    await waitFor(() => expect([worn('--tint'), worn('--leaf')]).toEqual([page, leaf]));
  });

  it('keeps music in the header, and the rest behind the portrait', async () => {
    serve();
    render(<App />);
    expect(pages().getAllByRole('button').map((button) => button.textContent)).toEqual(['Social', 'Library', 'Stats']);
    const devices = await behind('Devices');
    fireEvent.click(devices);
    expect(window.location.hash).toBe('#/devices');
    expect(screen.getByRole('heading', { level: 1, name: 'Devices' })).toBeTruthy();
    expect(devices.getAttribute('aria-current')).toBe('page');
    // The menu closes itself, which jsdom cannot show: the browser is told to on the button.
    expect(devices.getAttribute('popovertargetaction')).toBe('hide');
  });

  it('opens the menu under the portrait, wherever that is', async () => {
    serve();
    render(<App />);
    const portrait = await screen.findByRole('button', { name: 'kolb: settings and more' });
    vi.spyOn(portrait, 'getBoundingClientRect').mockReturnValue({ bottom: 60, right: 980 });
    fireEvent.click(portrait);
    expect(document.getElementById('you').style.top).toBe('68px');
  });

  it('offers the Server page to administrators only', async () => {
    serve();
    render(<App />);
    await screen.findByRole('heading', { name: 'Slow Tide' });
    expect((await menu()).queryByRole('button', { name: 'Server', hidden: true })).toBeNull();
    cleanup();

    serve('admin');
    render(<App />);
    expect(await behind('Server')).toBeTruthy();
  });

  it('opens an old address on the page it moved to, and follows the address', async () => {
    window.location.hash = '#/popular';
    serve();
    render(<App />);
    expect(pages().getByRole('button', { name: 'Stats' }).getAttribute('aria-current')).toBe('page');
    window.location.hash = '#/devices';
    await waitFor(() => expect(screen.getByRole('heading', { level: 1, name: 'Devices' })).toBeTruthy());
  });

  it('turns through the three themes and keeps the choice', async () => {
    serve();
    render(<App />);
    const seen = [];
    for (let turn = 0; turn < 3; turn++) {
      fireEvent.click(await behind(/^Theme:/));
      seen.push(document.documentElement.dataset.theme);
    }
    expect(seen).toEqual(['colour', 'night', 'cream']);
    expect(localStorage.getItem('agro.theme')).toBe('cream');
  });

  it('signs out from any page, behind the portrait', async () => {
    serve();
    render(<App />);
    fireEvent.click(await behind('Sign out'));
    expect(await screen.findByRole('button', { name: 'Log in' })).toBeTruthy();
    expect(getToken()).toBe('');
  });
});
