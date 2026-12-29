import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { forgetPeople } from '../../friends/people.js';
import { installFakeServer } from '../../test/fakeServer.js';
import ActivityFeed from './ActivityFeed.jsx';
import AddFriend from './AddFriend.jsx';
import FriendsGrid from './FriendsGrid.jsx';

const friend = (username, nowPlaying = null, profile = {}) => ({
  profile: { username, displayName: '', bio: '', showNowPlaying: true, ...profile },
  nowPlaying
});
const song = { isPlaying: true, trackTitle: 'Night Bus', artistName: 'Cassette Weather', artworkUrl: '/bus.jpg' };

beforeEach(() => {
  forgetPeople();
  installFakeServer();
});
afterEach(cleanup);

describe('the friends list', () => {
  it('says how to find friends only once it knows there are none', () => {
    const { rerender } = render(<FriendsGrid friends={[]} loaded={false} />);
    expect(screen.getByText('Loading…')).toBeTruthy();
    rerender(<FriendsGrid friends={[]} loaded />);
    expect(screen.getByText(/No friends yet/)).toBeTruthy();
  });

  it('puts whoever is listening first, in headphones, with the song and its cover', async () => {
    const { container } = render(<FriendsGrid friends={[friend('ada'), friend('ben', song, { displayName: 'Ben', bio: 'Tapes only' })]} loaded />);
    const [first, second] = container.querySelectorAll('.friend-row');
    expect(first.textContent).toContain('Ben');
    expect(first.textContent).toContain('Night Bus · Cassette Weather');
    expect(first.textContent).toContain('Tapes only');
    await waitFor(() => expect(first.querySelector('.avatar img').getAttribute('src')).toMatch(/\/listen-/));
    expect(first.querySelector('.friend-cover img').getAttribute('src')).toBe('/bus.jpg');
    expect(second.textContent).toContain('ada');
    expect(second.querySelector('.avatar img').getAttribute('src')).toMatch(/\/face-/);
  });

  it('draws a note for a song without a cover', () => {
    const { container } = render(<FriendsGrid friends={[friend('ben', { ...song, artworkUrl: null })]} loaded />);
    expect(container.querySelector('.friend-cover img')).toBeNull();
    expect(container.querySelector('.friend-cover svg')).toBeTruthy();
  });

  it('tells a quiet friend from one who keeps it private', () => {
    render(<FriendsGrid loaded friends={[
      friend('ada'),
      friend('ben', { isPlaying: false, updatedAt: '2026-11-01T00:00:00Z' }),
      friend('cleo', null, { showNowPlaying: false })
    ]} />);
    expect(screen.getByText('Not playing')).toBeTruthy();
    expect(screen.getByText(/^Last heard/)).toBeTruthy();
    expect(screen.getByText('Keeps it private')).toBeTruthy();
  });
});

describe('adding a friend', () => {
  it('sends whoever has a kolbxyz account there for a link', async () => {
    installFakeServer({
      graphql: { looks: [{ username: 'ada', name: 'Ada', animal: 'fox', coat: 1, planet: 'mint', colour: '', picture: '' }] },
      rest: { '/api/v1/kolbxyz/config': { body: { enabled: true, account: 'https://account.example.com' } } }
    });
    render(<AddFriend username="ada" />);
    const link = await screen.findByRole('link', { name: 'Send them a friend link' });
    expect(link.getAttribute('href')).toBe('https://account.example.com/#friends');
  });

  it('and says nothing of it on a server with its own accounts', async () => {
    const server = installFakeServer({ rest: { '/api/v1/kolbxyz/config': { body: { enabled: false } } } });
    render(<AddFriend username="ada" />);
    await waitFor(() => expect(server.fetched('/api/v1/kolbxyz/config')).toBe(true));
    expect(screen.queryByRole('link')).toBeNull();
  });
});

describe('the activity feed', () => {
  it('draws each kind of event, and one it does not know yet', () => {
    const at = '2026-11-01T00:00:00Z';
    const { container } = render(<ActivityFeed loaded items={[
      { username: 'ada', kind: 'NEW_FAVOURITE', summary: 'ada is getting into Cassette Weather — 6 tracks so far', artist: 'Cassette Weather', count: 6, at },
      { username: 'ada', kind: 'MILESTONE', summary: 'ada reached 1000 plays of Marlow Quay', artist: 'Marlow Quay', count: 1000, at },
      { username: 'ada', kind: 'ON_REPEAT', summary: 'ada has played Low Water by Marlow Quay 9 times today', artist: 'Marlow Quay', title: 'Low Water', count: 9, at },
      { username: 'ben', kind: 'SOMETHING_NEW', title: 'Slow Tide', at }
    ]} />);
    expect(container.querySelector('.disc-pink')).toBeTruthy();
    const said = [...container.querySelectorAll('.feed-text > span:first-child')].map((line) => line.lastChild.textContent.trim());
    expect(said.slice(0, 3)).toEqual([
      'is getting into Cassette Weather: 6 songs so far',
      'reached 1,000 plays of Marlow Quay',
      'played Low Water by Marlow Quay 9 times today'
    ]);
    expect(screen.getByText(/listened to Slow Tide/)).toBeTruthy();
  });
});
