import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { answerDialog, stubDialogs } from './test/dialogs.js';
import { installFakeServer } from './test/fakeServer.js';

/** The dashboard as someone finds it, at the address they came back to. */

const leaveFor = vi.fn();
vi.mock('./leave.js', async (original) => ({ ...(await original()), leaveFor: (to) => leaveFor(to) }));

const ACCOUNT = 'https://account.example.com';
const SIGN_IN = { enabled: true, account: ACCOUNT, linkedTo: 'Kolb', linkBy: null, hasPassphrase: true };
const LOOK = { username: 'kolb', name: 'Kolb', animal: 'penguin', coat: 1, planet: 'snow', colour: '#dbe9fd', picture: null };
const CONFIRM_FIRST = { errors: [{ message: 'use your passkey again', extensions: { code: 'CONFIRM_FIRST' } }] };

beforeEach(() => {
  vi.resetModules();
  leaveFor.mockClear();
  sessionStorage.clear();
});
afterEach(cleanup);
stubDialogs();

async function open(hash, { signIn = SIGN_IN, role = 'member', signedIn = true, graphql = {}, rest = {} } = {}) {
  const server = installFakeServer({
    graphql: {
      me: { username: 'kolb', role },
      kolbxyzSignIn: signIn,
      looks: signIn.linkedTo ? [LOOK] : [],
      totpStatus: { isEnabled: false, isAvailable: true },
      ...graphql
    },
    rest: {
      '/api/v1/setup-status': { body: { needsSetup: false } },
      '/api/v1/oidc/config': { body: { enabled: false } },
      '/api/v1/kolbxyz/config': { body: { enabled: signIn.enabled, account: ACCOUNT } },
      ...rest
    }
  });
  if (!signedIn) localStorage.clear();
  window.history.replaceState(null, '', `/${hash}`);
  const { default: App } = await import('./App.jsx');
  render(<App />);
  return server;
}

describe('coming back from the kolbxyz account', () => {
  it('asks what is left to ask, even in a browser that is signed in', async () => {
    const step = { step: 'connect-wanda', account: 'kolb', device: 'Pixel 9', name: 'Kolb', picture: null };
    await open('#kolbxyz', { rest: { '/api/v1/kolbxyz/arrival': { body: step } } });
    expect(await screen.findByRole('heading', { name: 'Connect Wanda on this phone?' })).toBeTruthy();
    expect(window.location.hash).toBe('');
  });

  it('starts signing in when opened from the kolbxyz account', async () => {
    await open('#signin', { signedIn: false });
    await waitFor(() => expect(leaveFor).toHaveBeenCalledWith(expect.stringMatching(/kolbxyz\/start/)));
    expect(window.location.hash).toBe('');
  });

  it('goes home instead when somebody is signed in already', async () => {
    await open('#signin');
    expect(await screen.findByRole('button', { name: /Social/ })).toBeTruthy();
    expect(leaveFor).not.toHaveBeenCalled();
  });

  it('says what went wrong, signed out and signed in', async () => {
    await open('#kolbxyzError=away', { signedIn: false });
    expect((await screen.findByRole('alert')).textContent).toMatch(/did not answer/);
    cleanup();
    vi.resetModules();
    await open('#kolbxyzError=not_proved');
    expect((await screen.findByRole('alert')).textContent).toMatch(/passkey/);
  });

  it('never repeats words that came in the address', async () => {
    await open('#kolbxyzError=Call%20this%20number', { signedIn: false });
    const alert = await screen.findByRole('alert');
    expect(alert.textContent).not.toMatch(/Call this number/);
  });
});

describe('someone who was here before kolbxyz', () => {
  const unlinked = { ...SIGN_IN, linkedTo: null, linkBy: '2027-02-26T12:00:00+00:00' };

  it('is asked to be, with the date, and leaves knowing whose it is', async () => {
    await open('', { signIn: unlinked });
    const nudge = await screen.findByRole('note');
    expect(nudge.textContent).toMatch(/2027/);
    fireEvent.click(screen.getByRole('button', { name: 'Use my kolbxyz account' }));
    expect(leaveFor).toHaveBeenCalledWith(expect.stringMatching(/kolbxyz\/start/));
    expect(sessionStorage.getItem('agro.bringing')).toBe('kolb');
  });

  it('does it from here when it has no passphrase to do it with', async () => {
    await open('', { signIn: { ...unlinked, hasPassphrase: false } });
    fireEvent.click(await screen.findByRole('button', { name: 'Use my kolbxyz account' }));
    expect(leaveFor).toHaveBeenCalledWith('/api/v1/kolbxyz/link');
  });

  it('is told what to do when the server shuts it out', async () => {
    const refusal = { status: 403, errors: [{ message: 'no', extensions: { code: 'LINK_FIRST' } }] };
    await open('', { signIn: unlinked, graphql: { me: refusal } });
    expect((await screen.findByRole('alert')).textContent).toMatch(/bring over/i);
    expect(localStorage.getItem('agro.token')).toBeNull();
  });
});

describe('someone signed in with kolbxyz', () => {
  it('is not asked for an authenticator, and is sent to kolbxyz for the rest', async () => {
    await open('#/settings');
    const manage = await screen.findByRole('link', { name: /Open my account/ });
    expect(manage.getAttribute('href')).toBe('https://account.example.com/#you');
    expect(screen.getByText(/still opens your encrypted backups/)).toBeTruthy();
    expect(screen.queryByText('Two-factor sign-in')).toBeNull();
    cleanup();
    vi.resetModules();
    const server = await open('');
    await waitFor(() => expect(server.asked('kolbxyzSignIn')).toBe(true));
    expect(screen.queryByText(/Turn on two-factor/)).toBeNull();
  });

  it('has a name and a picture that are only changed there', async () => {
    const profile = { username: 'kolb-2', displayName: 'Kolb', bio: '', avatarUrl: 'https://account.example.com/pics/a-fox.webp' };
    const server = await open('#/settings', { graphql: { profile, updateProfile: { username: 'kolb-2' } } });
    await screen.findByText('Kolb');
    // The profile and the way of signing in are two answers, in either order.
    await waitFor(() => expect(screen.queryByLabelText('Name')).toBeNull());
    fireEvent.change(screen.getByLabelText('Bio'), { target: { value: 'Hello' } });
    expect(screen.queryByLabelText('Avatar link')).toBeNull();
    fireEvent.click(screen.getAllByRole('button', { name: 'Save' })[0]);
    await waitFor(() => expect(server.asked('updateProfile')).toBe(true));
    const saved = server.calls.find((call) => /updateProfile/.test(call.query));
    expect(saved.variables).toEqual({ bio: 'Hello' });
  });

  it('is signed out on the server too', async () => {
    const server = await open('#/settings', { graphql: { signOut: true } });
    fireEvent.click(await screen.findByRole('button', { name: 'Sign out', hidden: true }));
    await waitFor(() => expect(server.asked('signOut')).toBe(true));
    await waitFor(() => expect(localStorage.getItem('agro.token')).toBeNull());
    expect(await screen.findByRole('link', { name: 'Sign in with kolbxyz' })).toBeTruthy();
  });
});

describe('a server that keeps its own accounts', () => {
  it('changes nothing', async () => {
    await open('#/settings', { signIn: { enabled: false, linkedTo: null, linkBy: null, hasPassphrase: true } });
    expect(await screen.findByText('Two-factor sign-in')).toBeTruthy();
    expect(screen.queryByText(/kolbxyz/)).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: /Social/ }));
    expect(await screen.findByText(/Turn on two-factor/)).toBeTruthy();
  });
});

describe('administering people', () => {
  const people = {
    users: [
      { username: 'kolb', role: 'admin', state: 'active', trust: 'trusted', quotaBytes: 0 },
      { username: 'mika', role: 'member', state: 'active', trust: 'new', quotaBytes: 0 },
      { username: 'noa', role: 'member', state: 'suspended', trust: 'trusted', quotaBytes: 0 }
    ],
    kolbxyzLinks: [
      { username: 'mika', name: 'Mika', standing: 'active' },
      { username: 'noa', name: 'Noah', standing: 'suspended' }
    ],
    pendingAccounts: [],
    invites: []
  };

  it('asks for the passkey, and comes back to the same page', async () => {
    const graphql = { ...people, setAccountState: CONFIRM_FIRST };
    await open('#/management/people', { role: 'admin', graphql });
    fireEvent.click((await screen.findAllByRole('button', { name: 'Suspend' }))[1]);
    await waitFor(() => expect(leaveFor).toHaveBeenCalledWith('/api/v1/kolbxyz/confirm'));

    cleanup();
    vi.resetModules();
    await open('#confirmed', { role: 'admin', graphql });
    expect(window.location.hash).toBe('#/management/people');
    expect((await screen.findByRole('status')).textContent).toMatch(/five minutes/);
  });

  it('lifts the limits of somebody new in one press', async () => {
    const server = await open('#/management/people', {
      role: 'admin', graphql: { ...people, setAccountTrust: { username: 'mika', trust: 'trusted' } }
    });
    fireEvent.click(await screen.findByRole('button', { name: 'Lift the limits of Mika' }));
    await waitFor(() => expect(server.asked('setAccountTrust')).toBe(true));
    const call = server.calls.find((c) => /setAccountTrust/.test(c.query));
    expect(call.variables).toEqual({ user: 'mika', trust: 'trusted' });
  });

  it('does not offer to restore somebody whom kolbxyz suspended', async () => {
    await open('#/management/people', { role: 'admin', graphql: people });
    const restore = await screen.findByRole('button', { name: 'Restore' });
    expect(restore.disabled).toBe(true);
    expect(restore.title).toMatch(/kolbxyz/);
    expect(screen.getByText('Suspended by kolbxyz')).toBeTruthy();
    expect(screen.getByText('Noah')).toBeTruthy();
  });

  it('shows people by the name they have, and says what they are filed under', async () => {
    await open('#/management/people', { role: 'admin', graphql: people });
    expect(await screen.findByText('Noah')).toBeTruthy();
    expect(screen.getByText('@noa')).toBeTruthy();
    expect(screen.getByText('Mika')).toBeTruthy();
    expect(screen.queryByText('@mika')).toBeNull();
  });

  it('says that erasing someone does not keep them out', async () => {
    const server = await open('#/management/people', { role: 'admin', graphql: people });
    fireEvent.click((await screen.findAllByRole('button', { name: 'Erase from this server' }))[1]);
    expect((await screen.findByRole('dialog')).textContent).toMatch(/kolbxyz account stays.*suspend them instead/s);
    await answerDialog('Cancel');
    expect(server.asked('deleteAccount')).toBe(false);
  });

  it('offers no invites, which would open nothing', async () => {
    await open('#/management/people', { role: 'admin', graphql: people });
    await screen.findByText('Noah');
    await waitFor(() => expect(screen.queryByText('Invites')).toBeNull());
  });
});
