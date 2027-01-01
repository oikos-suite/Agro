import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, render, screen, waitFor } from '@testing-library/react';
import { installFakeServer } from '../test/fakeServer.js';
import Avatar from '../Avatar.jsx';
import Scene from '../stage/Scene.jsx';
import PeopleTab from '../tabs/PeopleTab.jsx';
import FriendRequests from '../tabs/social/FriendRequests.jsx';
import ProfileSection from '../tabs/settings/ProfileSection.jsx';
import { PLANETS, danceOf, lookFrom, lookOf, pictureOf, sleepOf, stepsOf } from './look.js';
import PersonName from './PersonName.jsx';
import { forgetPeople } from './people.js';

const account = 'https://account.example';
const chosen = { username: 'kolb', name: 'K', animal: 'penguin', coat: 1, planet: 'snow', colour: '#dbe9fd', picture: `${account}/pics/a-penguin.webp` };
/** A server that hands sign-in to the kolbxyz account, and knows these people there. */
const linked = (looks = [chosen]) => installFakeServer({
  graphql: { looks, kolbxyzSignIn: { enabled: true, account } }
});
const alone = () => installFakeServer({ graphql: { looks: [], kolbxyzSignIn: { enabled: false, account: null } } });
const picture = (container) => container.querySelector('.avatar img')?.getAttribute('src');
/** The names asked about, question by question. The first names nobody: it is about the circle. */
const looksAsked = (server) => server.calls.filter((call) => /\blooks\b/.test(call.query)).map((call) => call.variables.usernames);

beforeEach(forgetPeople);
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe('people with a kolbxyz account', () => {
  it('are drawn and named as they chose there', async () => {
    linked();
    const { container } = render(<><Avatar username="kolb" /><PersonName username="kolb" at /></>);
    expect(picture(container)).toBeUndefined();
    await waitFor(() => expect(picture(container)).toBe('/friends/face-penguin-1.webp'));
    expect(container.textContent).toBe('K');
  });

  it('sleep on their own planet while nothing plays', async () => {
    linked();
    const { container } = render(<Scene username="kolb" handoff={null} nodes={[]} friends={[]} />);
    expect(await screen.findByRole('heading', { name: 'Hi, K!' })).toBeTruthy();
    expect(container.querySelector('.dancer img').getAttribute('src')).toBe('/friends/sleep-penguin-1.webp');
    expect(container.querySelector('.ground')).toBeTruthy();
  });

  it('go by one name on a friend’s planet and in a request', async () => {
    linked();
    const profile = { username: 'kolb', displayName: 'Kolb Before', bio: '', showNowPlaying: true };
    const { container } = render(<>
      <Scene username="nova" handoff={null} nodes={[]} friends={[{ profile, nowPlaying: null }]} />
      <FriendRequests requests={[{ username: 'kolb', displayName: 'Kolb Before', outgoing: false }]} />
    </>);
    await waitFor(() => expect(screen.getAllByText('K')).toHaveLength(2));
    expect(container.textContent).not.toMatch(/@|Kolb Before/);
  });

  it('change their name and animal on the account, not here', async () => {
    linked();
    const profile = { displayName: 'K', bio: 'Slow songs', avatarUrl: '' };
    const signIn = { enabled: true, linkedTo: 'K', linkBy: null, hasPassphrase: false };
    render(<ProfileSection username="kolb" signIn={signIn} profile={profile} visibility={{}} />);
    const link = await screen.findByRole('link', { name: /Open my account/ });
    expect(link.getAttribute('href')).toBe(`${account}/#you`);
    expect(screen.queryByLabelText('Name')).toBeNull();
    expect(screen.queryByLabelText('Avatar link')).toBeNull();
    expect(screen.getByLabelText('Bio').value).toBe('Slow songs');
    expect(screen.queryByText(/old passphrase/)).toBeNull();
  });

  it('go by it while they wait to be let in', async () => {
    installFakeServer({
      graphql: { looks: [chosen], kolbxyzSignIn: { enabled: true, account }, pendingAccounts: [{ username: 'kolb', createdAt: '2026-12-28T10:00:00Z' }], users: [], invites: [] }
    });
    render(<PeopleTab me="nova" />);
    expect(await screen.findByText('K')).toBeTruthy();
  });

  it('are asked about together, once, but for those around whoever is signed in', async () => {
    const server = linked();
    const { container } = render(<>{['kolb', 'nova', 'kolb', 'otis'].map((name, i) => <Avatar key={i} username={name} />)}</>);
    await waitFor(() => expect(container.querySelectorAll('.avatar img')).toHaveLength(4));
    expect(looksAsked(server)).toEqual([undefined, ['nova', 'otis']]);
  });

  it('are asked about again when the page comes back into view', async () => {
    vi.useFakeTimers({ toFake: ['Date'] });
    linked();
    const { container } = render(<Avatar username="kolb" />);
    await waitFor(() => expect(picture(container)).toBe('/friends/face-penguin-1.webp'));

    linked([{ ...chosen, animal: 'fox', coat: 2 }]);
    const comeBack = () => act(async () => { document.dispatchEvent(new Event('visibilitychange')); });
    await comeBack();
    expect(picture(container)).toBe('/friends/face-penguin-1.webp');
    vi.advanceTimersByTime(11_000);
    await comeBack();
    await waitFor(() => expect(picture(container)).toBe('/friends/face-fox-2.webp'));

    // A lost connection does not turn anybody into somebody else.
    globalThis.fetch = vi.fn(async () => { throw new TypeError('offline'); });
    vi.advanceTimersByTime(11_000);
    await comeBack();
    expect(picture(container)).toBe('/friends/face-fox-2.webp');
  });
});

describe('people without one', () => {
  it('go by their username, which also decides their animal', async () => {
    const server = alone();
    const { container } = render(<><Avatar username="nova" /><PersonName username="nova" at /></>);
    await waitFor(() => expect(picture(container)).toBe(pictureOf(lookOf('nova'), 'face')));
    expect(container.textContent).toBe('@nova');
    expect(looksAsked(server)).toEqual([undefined]);
  });

  it('show the username behind a request, whatever name it goes by', async () => {
    alone();
    render(<FriendRequests requests={[{ username: 'nova2', displayName: 'Nova', outgoing: true }]} />);
    expect(await screen.findByText('@nova2 · Not answered yet')).toBeTruthy();
  });

  it('keep their name and picture here', async () => {
    alone();
    const onProfileChange = vi.fn();
    render(<ProfileSection username="nova" profile={{ displayName: 'Nova', bio: '', avatarUrl: '' }} visibility={{}} onProfileChange={onProfileChange} />);
    expect(screen.getByLabelText('Name').value).toBe('Nova');
    expect(screen.queryByRole('link', { name: /Open my account/ })).toBeNull();
  });
});

describe('a look newer than this dashboard', () => {
  it('still draws the person', () => {
    const look = lookFrom({ ...chosen, animal: 'otter', planet: 'desert', colour: '#ffddaa', picture: `${account}/pics/a-otter.webp` });
    expect(pictureOf(look, 'dance')).toBe(`${account}/pics/a-otter.webp`);
    expect(look.planet).toEqual({ ...PLANETS[0], page: '#ffddaa' });
    expect([danceOf(look), stepsOf(look), sleepOf(look)]).toEqual(['', '', '']);
    expect(pictureOf(lookFrom({ ...chosen, coat: 9 }), 'face')).toBe('/friends/face-penguin-0.webp');
  });
});
