import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { installFakeServer } from '../test/fakeServer.js';
import { danceOf, lookOf, pictureOf, sleepOf, stepsOf } from '../friends/look.js';
import { forgetPeople } from '../friends/people.js';
import PlanetStage from './PlanetStage.jsx';
import Scene from './Scene.jsx';

/** The ground itself needs a graphics card: ground.test.jsx hears what it is asked to draw. */
vi.mock('../../../docs/globe/turntable.js', () => ({ sleeve: vi.fn(), turntable: () => null }));

const phone = { deviceId: 'd1', petname: 'Pocket', clientType: 'WandaAndroid' };
const session = {
  title: 'Slow Tide', artist: 'Marlow Quay', album: 'Low Water', artworkUrl: '/art.jpg', opened: false,
  positionMs: 60_000, durationMs: 180_000, isPlaying: true, deviceId: 'd1', encryptedPayload: null
};
/** What the server sends for a sealed session: placeholders, until this tab's key opens it. */
const sealed = { ...session, title: 'Placeholder', artist: 'Placeholder artist', encryptedPayload: 'ciphertext' };
const song = { isPlaying: true, trackTitle: 'Night Bus', artistName: 'Cassette Weather', artworkUrl: '/bus.jpg' };
const friend = (username, nowPlaying = null, profile = {}) => ({
  profile: { username, displayName: '', bio: '', showNowPlaying: true, ...profile },
  nowPlaying
});

const home = (handoff, friends = []) => <Scene username="kolb" handoff={handoff} nodes={[phone]} friends={friends} onUnlocked={() => {}} />;
/** jsdom lays nothing out, so the page is as wide as the test says. */
const asWideAs = (width) => vi.stubGlobal('ResizeObserver', class {
  constructor(tell) { this.tell = tell; }
  observe() { this.tell([{ contentRect: { width } }]); }
  disconnect() {}
});
const me = (container) => container.querySelector('.spot-me');
const names = (list) => within(list).getAllByRole('listitem').map((item) => item.querySelector('b').textContent);

beforeEach(() => {
  forgetPeople();
  installFakeServer();
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe('the person at home', () => {
  it('is greeted, asleep and without a cover, while nothing has played', async () => {
    const { container } = render(home(null));
    expect(await screen.findByRole('heading', { name: 'Hi, kolb!' })).toBeTruthy();
    expect(container.querySelector('.dancer img').getAttribute('src')).toBe(sleepOf(lookOf('kolb')));
    expect(container.querySelector('.spot-cover')).toBeNull();
    expect(screen.queryByRole('list')).toBeNull();
  });

  it('dances in front of the cover of what plays, and is told where', async () => {
    const { container } = render(home(session));
    expect(screen.getByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    for (const text of ['Marlow Quay', 'Pocket', '3:00']) expect(screen.getByText(text)).toBeTruthy();
    expect(container.querySelector('.spot-cover img').getAttribute('src')).toBe('/art.jpg');
    await waitFor(() => expect(container.querySelector('.poses img').getAttribute('src')).toBe(danceOf(lookOf('kolb'))));
  });

  it('falls asleep when the music pauses, and wakes up to dance when it goes on', async () => {
    const { container, rerender } = render(home({ ...session, isPlaying: false }));
    await waitFor(() => expect(container.querySelector('.is-asleep img').getAttribute('src')).toBe(sleepOf(lookOf('kolb'))));
    expect(container.querySelector('.snores')).toBeTruthy();
    expect(container.querySelector('.is-playing, .dance')).toBeNull();
    rerender(home(session));
    expect(container.querySelector('.is-asleep, .snores')).toBeNull();
    expect(container.querySelector('.dance')).toBeTruthy();
  });

  it('offers to unlock a private session without giving anything away', () => {
    const { container } = render(home(sealed));
    expect(screen.getByRole('heading', { name: 'Private session' })).toBeTruthy();
    expect(screen.getByText('Only your devices can read this one.')).toBeTruthy();
    expect(screen.getByText('Private')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Unlock' })).toBeTruthy();
    expect(container.textContent).not.toContain('Placeholder');
    expect(container.innerHTML).not.toContain('/art.jpg');
    expect(container.querySelector('.spot-cover svg')).toBeTruthy();
  });
});

describe('friends on the same planet', () => {
  const crowd = [
    friend('cleo', null, { showNowPlaying: false }),
    friend('ada'),
    friend('dan', { isPlaying: false, updatedAt: '2026-11-01T00:00:00Z' }),
    friend('ben', song, { displayName: 'Ben' }),
    friend('eve', { isPlaying: false, updatedAt: '2026-11-02T00:00:00Z' })
  ];

  it('come in a row on a phone: who listens first, then who listened last, then who keeps it private', () => {
    render(home(null, crowd));
    expect(names(screen.getByRole('list', { name: 'Friends' }))).toEqual(['Ben', 'eve', 'dan', 'ada', 'cleo']);
  });

  it('stand on both sides where there is room, and the rest in the row', () => {
    asWideAs(1000);
    render(home(null, crowd));
    const [around, inFront] = screen.getAllByRole('list', { name: 'Friends' });
    expect(names(around)).toEqual(['Ben', 'eve']);
    expect([...around.children].map((one) => one.style.getPropertyValue('--x'))).toEqual(['290px', '-290px']);
    expect(names(inFront)).toEqual(['dan', 'ada', 'cleo']);
    cleanup();
    asWideAs(4000);
    render(home(null, crowd));
    expect(screen.getAllByRole('list')).toHaveLength(1);
    expect(document.querySelector('.in-front')).toBeNull();
  });

  it('dance in front of their song, lighter to fetch than the person, or sleep', async () => {
    const { container } = render(home(null, crowd));
    const [ben, eve] = container.querySelectorAll('.friend');
    expect(ben.querySelector('.spot-cover img').getAttribute('src')).toBe('/bus.jpg');
    expect(ben.textContent).toContain('Night Bus');
    expect(within(ben).getByTitle('Night Bus · Cassette Weather')).toBeTruthy();
    await waitFor(() => expect(ben.querySelector('.poses img').getAttribute('src')).toBe(stepsOf(lookOf('ben'))));
    expect(eve.querySelector('.is-asleep img').getAttribute('src')).toBe(sleepOf(lookOf('eve')));
    expect(eve.querySelector('.spot-cover')).toBeNull();
  });

  it('have a note for a song without a cover, and say who they really are', () => {
    const { container } = render(home(null, [friend('ben', { ...song, artworkUrl: null }, { displayName: 'Ada' })]));
    expect(container.querySelector('.friend .spot-cover svg')).toBeTruthy();
    expect(screen.getByTitle('@ben').textContent).toBe('Ada');
  });

  it('are told apart when quiet: one who has nothing, one who has stopped, one who keeps it private', async () => {
    const { container } = render(home(null, crowd));
    expect(screen.getByText('Not playing')).toBeTruthy();
    expect(screen.getAllByText(/2026/)).toHaveLength(2);
    expect(screen.getByText('Keeps it private')).toBeTruthy();
    // Awake: that somebody listens to nothing would be saying something.
    const cleo = container.querySelector('.friend:last-child');
    await waitFor(() => expect(cleo.querySelector('.dancer img').getAttribute('src')).toBe(pictureOf(lookOf('cleo'), 'dance')));
  });
});

describe('the dance', () => {
  it('just stands there when there is no picture of it asleep', () => {
    const { container } = render(<PlanetStage dancer="/otter.webp" asleep="" planet="snow" playing={false} />);
    expect(container.querySelector('.dancer img').getAttribute('src')).toBe('/otter.webp');
    expect(container.querySelector('.is-asleep, .snores')).toBeNull();
  });

  it('keeps the still picture until the poses are unpacked, and for good when they are lost', async () => {
    const { container } = render(home(session));
    const poses = await waitFor(() => container.querySelector('.poses img') ?? Promise.reject(new Error('no poses')));
    const still = () => me(container).querySelector('.dance > img');
    poses.decode = vi.fn(() => Promise.reject(new Error('an empty file')));
    await act(async () => { fireEvent.load(poses); });
    expect(still().getAttribute('src')).toBe(pictureOf(lookOf('kolb'), 'dance'));
    poses.decode = vi.fn(() => Promise.resolve());
    await act(async () => { fireEvent.load(poses); });
    expect(still()).toBeNull();
  });

  it('is not for somebody who asks for less motion', async () => {
    vi.stubGlobal('matchMedia', () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
    const { container } = render(home(session));
    await waitFor(() => expect(container.querySelector('.dancer img')).toBeTruthy());
    expect(container.querySelector('.dance')).toBeNull();
  });
});
