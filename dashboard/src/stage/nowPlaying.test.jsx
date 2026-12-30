import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import NowBar from '../components/NowBar.jsx';
import Progress from './Progress.jsx';
import { describeSession, stillPlaying } from './useNowPlaying.js';

const phone = { deviceId: 'd1', petname: 'Pocket', clientType: 'WandaAndroid' };
const laptop = { deviceId: 'd2', petname: 'Desk', clientType: 'wander' };
const session = {
  title: 'Slow Tide', artist: 'Marlow Quay', album: 'Low Water', artworkUrl: '/art.jpg', opened: false,
  positionMs: 60_000, durationMs: 180_000, isPlaying: true, deviceId: 'd1', encryptedPayload: null
};
/** What the server sends for a sealed session: placeholders, until this tab's key opens it. */
const sealed = { ...session, title: 'Placeholder', artist: 'Placeholder artist', encryptedPayload: 'ciphertext' };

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
