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

describe('the dashboard', () => {
  it('lets the animal sleep once a player has gone quiet without a word', async () => {
    const updatedAt = new Date(Date.now() - 6 * 60_000).toISOString();
    serve('member', { playbackHandoff: { ...playbackHandoff, updatedAt }, activeNodes });
    const { container } = render(<App />);
    expect(await screen.findByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    expect(container.querySelector('.is-playing')).toBeNull();
    await waitFor(() => expect(container.querySelector('.dancer.is-asleep')).toBeTruthy());
  });

  it('plays on the stage on Social, and in the bar on every other page', async () => {
    serve();
    const { container } = render(<App />);
    expect(await screen.findByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    expect(container.querySelector('.modern-now-bar')).toBeNull();

    go('Library');
    expect(screen.getByRole('heading', { level: 1, name: 'Library' })).toBeTruthy();
    expect(container.querySelector('.modern-now-bar').textContent).toContain('Slow Tide');
    expect(container.querySelector('.now-stage')).toBeNull();
    expect(window.location.hash).toBe('#/library');

    fireEvent.click(screen.getByRole('button', { name: 'Agro' }));
    expect(container.querySelector('.now-stage')).toBeTruthy();
  });

  it('shows no bar when nothing has played', async () => {
    serve('member', { activeNodes });
    const { container } = render(<App />);
    expect(await screen.findByRole('heading', { name: 'Hi, kolb!' })).toBeTruthy();
    go('Stats');
    expect(container.querySelector('.modern-now-bar')).toBeNull();
  });

  it('takes the colour of the planet of whoever is signed in', async () => {
    serve();
    render(<App />);
    const tint = () => document.documentElement.style.getPropertyValue('--tint');
    await waitFor(() => expect(tint()).toBe(lookOf('kolb').planet.page));
  });

  it('offers the Server page to administrators only', async () => {
    serve();
    render(<App />);
    await screen.findByRole('heading', { name: 'Slow Tide' });
    expect(pages().queryByRole('button', { name: 'Server' })).toBeNull();
    cleanup();

    serve('admin');
    render(<App />);
    await waitFor(() => expect(pages().getByRole('button', { name: 'Server' })).toBeTruthy());
  });

  it('opens an old address on the page it moved to, and follows the address', async () => {
    window.location.hash = '#/popular';
    serve();
    render(<App />);
    expect(pages().getByRole('button', { name: 'Stats' }).getAttribute('aria-current')).toBe('page');
    window.location.hash = '#/devices';
    await waitFor(() => expect(pages().getByRole('button', { name: 'Devices' }).getAttribute('aria-current')).toBe('page'));
  });

  it('turns through the three themes and keeps the choice', () => {
    serve();
    render(<App />);
    const turn = () => fireEvent.click(screen.getByRole('button', { name: /^Theme:/ }));
    const seen = [1, 2, 3].map(() => {
      turn();
      return document.documentElement.dataset.theme;
    });
    expect(seen).toEqual(['colour', 'night', 'cream']);
    expect(localStorage.getItem('agro.theme')).toBe('cream');
  });

  it('signs out from Settings, reached through your own name', async () => {
    serve();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Signed in as kolb. Open settings.' }));
    fireEvent.click(screen.getByRole('button', { name: 'Sign out' }));
    expect(await screen.findByRole('button', { name: 'Log in' })).toBeTruthy();
    expect(getToken()).toBe('');
  });
});
