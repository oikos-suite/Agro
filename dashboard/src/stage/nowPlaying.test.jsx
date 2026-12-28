import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { installFakeServer } from '../test/fakeServer.js';
import { forgetPeople } from '../friends/people.js';
import NowBar from '../components/NowBar.jsx';
import { danceOf, lookOf, pictureOf, sleepOf } from '../friends/look.js';
import NowStage from './NowStage.jsx';
import PlanetStage from './PlanetStage.jsx';
import Progress from './Progress.jsx';
import { describeSession, stillPlaying } from './useNowPlaying.js';

/** The globe itself needs a graphics card, so these tests only hear what it is asked to draw. */
const { change, sleeve } = vi.hoisted(() => ({ change: vi.fn(), sleeve: vi.fn(async (url) => ({ url })) }));
vi.mock('../../../docs/globe/turntable.js', () => ({ sleeve, turntable: () => ({ add: () => ({ change, remove() {} }) }) }));

const phone = { deviceId: 'd1', petname: 'Pocket', clientType: 'WandaAndroid' };
const laptop = { deviceId: 'd2', petname: 'Desk', clientType: 'wander' };
const session = {
  title: 'Slow Tide', artist: 'Marlow Quay', album: 'Low Water', artworkUrl: '/art.jpg', opened: false,
  positionMs: 60_000, durationMs: 180_000, isPlaying: true, deviceId: 'd1', encryptedPayload: null
};
/** What the server sends for a sealed session: placeholders, until this tab's key opens it. */
const sealed = { ...session, title: 'Placeholder', artist: 'Placeholder artist', encryptedPayload: 'ciphertext' };

beforeEach(() => {
  vi.clearAllMocks();
  forgetPeople();
  installFakeServer();
});
afterEach(cleanup);

describe('describeSession', () => {
  it('names the device and knows a phone from a computer', () => {
    expect(describeSession(session, [phone, laptop])).toMatchObject({ device: 'Pocket', onPhone: true, total: '3:00' });
    expect(describeSession({ ...session, deviceId: 'd2' }, [phone, laptop])).toMatchObject({ device: 'Desk', onPhone: false });
  });

  it('falls back to the device id, and to dashes for an unknown length', () => {
    expect(describeSession({ ...session, durationMs: 0 }, [])).toMatchObject({ device: 'd1', onPhone: false, total: '--:--' });
  });

  it('never shows the placeholders of a session this tab cannot open', () => {
    expect(describeSession(sealed, [phone])).toMatchObject({ locked: true, title: 'Private session', artist: '', album: '', artwork: '' });
  });

  it('shows a sealed session once it is opened', () => {
    expect(describeSession({ ...sealed, title: 'Slow Tide', opened: true }, [phone])).toMatchObject({ sealed: true, locked: false, title: 'Slow Tide' });
  });
});

describe('stillPlaying', () => {
  const now = Date.parse('2026-12-28T18:00:00Z');
  it('believes a player that spoke lately, and not one that went quiet or never said when', () => {
    expect(stillPlaying({ isPlaying: true, updatedAt: '2026-12-28T17:59:30.123456789+00:00' }, now)).toBe(true);
    expect(stillPlaying({ isPlaying: false, updatedAt: '2026-12-28T17:59:30Z' }, now)).toBe(false);
    expect(stillPlaying({ isPlaying: true, updatedAt: '2026-12-28T17:54:59Z' }, now)).toBe(false);
    expect(stillPlaying({ isPlaying: true }, now)).toBe(false);
  });
});

describe('the stage', () => {
  const stage = (handoff) => render(<NowStage username="kolb" handoff={handoff} nodes={[phone]} onUnlocked={() => {}} />);

  it('greets the person, with their own animal asleep and no record, while nothing has played', async () => {
    const { container } = stage(null);
    expect(await screen.findByRole('heading', { name: 'Hi, kolb!' })).toBeTruthy();
    expect(container.querySelector('.dancer img').getAttribute('src')).toBe(sleepOf(lookOf('kolb')));
    await waitFor(() => expect(change).toHaveBeenCalledWith({ image: null }));
    expect(sleeve).not.toHaveBeenCalled();
  });

  it('wears the cover that plays as its record, and dances', async () => {
    const { container } = stage(session);
    expect(screen.getByRole('heading', { name: 'Slow Tide' })).toBeTruthy();
    expect(screen.getByText('Marlow Quay')).toBeTruthy();
    expect(container.querySelector('.planet-stage').classList.contains('is-playing')).toBe(true);
    await waitFor(() => expect(container.querySelector('.poses img').getAttribute('src')).toBe(danceOf(lookOf('kolb'))));
    await waitFor(() => expect(change).toHaveBeenCalledWith({ image: { url: '/art.jpg' } }));
  });

  it('falls asleep when the music pauses, and wakes up to dance when it goes on', async () => {
    const at = (isPlaying) => <NowStage username="kolb" handoff={{ ...session, isPlaying }} nodes={[phone]} onUnlocked={() => {}} />;
    const { container, rerender } = render(at(false));
    await waitFor(() => expect(container.querySelector('.is-asleep img').getAttribute('src')).toBe(sleepOf(lookOf('kolb'))));
    expect(container.querySelector('.snores')).toBeTruthy();
    expect(container.querySelector('.is-playing')).toBeNull();
    expect(container.querySelector('.dance')).toBeNull();
    rerender(at(true));
    expect(container.querySelector('.is-asleep, .snores')).toBeNull();
    expect(container.querySelector('.dance')).toBeTruthy();
  });

  it('just stands there when there is no picture of it asleep', () => {
    const { container } = render(<PlanetStage dancer="/otter.webp" asleep="" planet="snow" playing={false} />);
    expect(container.querySelector('.dancer img').getAttribute('src')).toBe('/otter.webp');
    expect(container.querySelector('.is-asleep, .snores')).toBeNull();
  });

  it('keeps the still picture until the dance is unpacked, and for good when it is lost', async () => {
    const { container } = stage(session);
    const poses = await waitFor(() => container.querySelector('.poses img') ?? Promise.reject(new Error('no poses')));
    const still = () => container.querySelector('.dance > img');
    poses.decode = vi.fn(() => Promise.reject(new Error('an empty file')));
    await act(async () => { fireEvent.load(poses); });
    expect(still().getAttribute('src')).toBe(pictureOf(lookOf('kolb'), 'dance'));
    poses.decode = vi.fn(() => Promise.resolve());
    await act(async () => { fireEvent.load(poses); });
    expect(still()).toBeNull();
  });

  it('does not dance for somebody who asks for less motion', async () => {
    vi.stubGlobal('matchMedia', () => ({ matches: true }));
    const { container } = stage(session);
    await waitFor(() => expect(container.querySelector('.dancer img')).toBeTruthy());
    expect(container.querySelector('.dance')).toBeNull();
    vi.unstubAllGlobals();
  });

  it('offers to unlock a private session without giving anything away', async () => {
    const { container } = stage(sealed);
    expect(screen.getByRole('heading', { name: 'Private session' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Unlock' })).toBeTruthy();
    expect(container.textContent).not.toContain('Placeholder');
    expect(container.innerHTML).not.toContain('/art.jpg');
    await waitFor(() => expect(sleeve).toHaveBeenCalled());
    expect(sleeve).not.toHaveBeenCalledWith('/art.jpg');
  });
});

describe('the player bar', () => {
  const bar = (handoff, nodes = [phone]) => render(<NowBar lastHandoff={handoff} nodes={nodes} onUnlocked={() => {}} />);

  it('shows the song, its cover and where it plays', () => {
    const { container } = bar(session);
    for (const text of ['Slow Tide', 'Marlow Quay', 'Low Water', 'Pocket']) expect(screen.getByText(text)).toBeTruthy();
    expect(container.querySelector('.now-bar-art').getAttribute('src')).toBe('/art.jpg');
    expect(screen.queryByText('Private')).toBeNull();
  });

  it('keeps a sealed session private until it is unlocked', () => {
    const { container } = bar(sealed, []);
    expect(screen.getByText('Private session')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Unlock' })).toBeTruthy();
    expect(container.textContent).not.toContain('Placeholder');
    expect(container.querySelector('.now-bar-art')).toBeNull();
  });
});

describe('the progress line', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());
  const line = (handoff) => {
    const { container } = render(<Progress handoff={handoff} total="3:00" />);
    return { clock: container.querySelector('.time-display'), fill: container.querySelector('.now-progress-fill') };
  };

  it('moves on its own while the song plays', () => {
    const { clock, fill } = line(session);
    expect(clock.textContent).toBe('1:00');
    vi.advanceTimersByTime(30_050);
    expect(clock.textContent).toBe('1:30');
    expect(fill.style.animationDuration).toBe('180000ms');
    expect(fill.style.animationDelay).toBe('-60000ms');
    expect(fill.style.animationPlayState).toBe('running');
  });

  it('stops at the end of the song', () => {
    const { clock } = line({ ...session, positionMs: 179_000 });
    vi.advanceTimersByTime(10_000);
    expect(clock.textContent).toBe('3:00');
    expect(vi.getTimerCount()).toBe(0);
  });

  it('stays where it is when paused, and empty when the length is unknown', () => {
    const { clock, fill } = line({ ...session, isPlaying: false });
    vi.advanceTimersByTime(5000);
    expect(clock.textContent).toBe('1:00');
    expect(fill.style.animationPlayState).toBe('paused');
    expect(line({ ...session, durationMs: 0 }).fill.style.animation).toMatch(/none/);
  });
});
