import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { forgetPeople } from '../../friends/people.js';
import { installFakeServer } from '../../test/fakeServer.js';
import ActivityFeed from './ActivityFeed.jsx';
import AddFriend from './AddFriend.jsx';
import CircleLists from './CircleLists.jsx';
import CircleRecap from './CircleRecap.jsx';

beforeEach(() => {
  forgetPeople();
  installFakeServer();
});
afterEach(cleanup);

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
    const said = [...container.querySelectorAll('.feed-text > span:first-child')].map((line) => line.lastChild.textContent.trim());
    expect(said.slice(0, 3)).toEqual([
      'is getting into Cassette Weather: 6 songs so far',
      'reached 1,000 plays of Marlow Quay',
      'played Low Water by Marlow Quay 9 times today'
    ]);
    expect(screen.getByText(/listened to Slow Tide/)).toBeTruthy();
  });
});

describe('the circle', () => {
  const recap = {
    period: 'WEEK', members: ['ada', 'ben'], anthem: { title: 'Slow Tide', artist: 'Marlow Quay', plays: 12 }, trendsetter: null,
    topTracks: [{ name: 'Slow Tide — Marlow Quay', value: 12 }], topArtists: [], matrix: []
  };

  it('tells the song of the period and who was in it, and nobody ahead of the others when nobody was', () => {
    const { container } = render(<CircleRecap recap={recap} />);
    expect(screen.getByText('Anthem of the week')).toBeTruthy();
    expect(container.querySelector('.stats-top-title').textContent).toBe('Slow Tide');
    expect(screen.getByText('2 in the circle')).toBeTruthy();
    expect(screen.queryByText('Trendsetter')).toBeNull();
  });

  it('says so where a list has nothing yet', () => {
    const { container } = render(<CircleLists recap={recap} />);
    expect(container.querySelector('.rank-row').textContent).toBe('1Slow TideMarlow Quay12');
    expect(screen.getByText('Nothing yet.')).toBeTruthy();
    expect(screen.getByText('Nobody to compare yet.')).toBeTruthy();
  });
});
