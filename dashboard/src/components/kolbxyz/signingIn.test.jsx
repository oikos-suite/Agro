import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { installFakeServer } from '../../test/fakeServer.js';
import { getToken } from '../../api.js';
import { leaveFor } from '../../leave.js';
import SignedOut from '../../SignedOut.jsx';
import Arrival from './Arrival.jsx';

vi.mock('../../leave.js', async (original) => ({ ...(await original()), leaveFor: vi.fn() }));
vi.mock('../../vault.js', async (original) => ({ ...(await original()), unlockPresence: vi.fn(async () => {}) }));

const { unlockPresence } = await import('../../vault.js');

beforeEach(() => vi.clearAllMocks());
afterEach(() => {
  cleanup();
  sessionStorage.clear();
});

const noop = () => {};
const type = (element, value) => fireEvent.change(element, { target: { value } });
const press = (name) => fireEvent.click(screen.getByRole('button', { name }));

const KOLB = { name: 'Kolb', picture: null };
const FIRST = { step: 'first-time', canLink: true, signupsOpen: true, ...KOLB };
const READY = { step: 'ready', account: 'kolb', device: 'Firefox on Linux', ...KOLB };
const SESSION = {
  username: 'kolb', role: 'member', token: 'new-token-0123456789abcdef', vaultSalt: '00ff', vaultKeyWrapped: 'd3JhcHBlZA=='
};
const API = '/api/v1/kolbxyz';

/** A server that signs in with kolbxyz, where someone has just come back and is asked `step`. */
function serverAsking(step, rest = {}) {
  const server = installFakeServer({
    graphql: { signOut: true },
    rest: {
      [`${API}/arrival`]: { body: step },
      [`${API}/session`]: { body: SESSION },
      ...rest
    }
  });
  localStorage.clear();
  return server;
}

const refused = (status, error, more = {}) => ({ status, body: { error, ...more } });
const sent = (server, path) => server.calls.filter((call) => call.url.split('?')[0] === `${API}${path}`);

describe('the sign-in page', () => {
  const signedOut = (enabled, oidc = { enabled: false }, props = {}) => {
    installFakeServer({
      rest: {
        '/api/v1/setup-status': { body: { needsSetup: false } },
        '/api/v1/oidc/config': { body: oidc },
        [`${API}/config`]: enabled ? { body: { enabled: true, account: 'https://account.example.com' } } : { body: { enabled: false } }
      }
    });
    localStorage.clear();
    render(<SignedOut onSignedIn={noop} {...props} />);
  };

  it('has one button where the server signs in with kolbxyz', async () => {
    signedOut(true);
    const button = await screen.findByRole('link', { name: 'Sign in with kolbxyz' });
    expect(button.getAttribute('href')).toMatch(/^\/api\/v1\/kolbxyz\/start\?device=\S+$/);
    expect(screen.queryByLabelText('Passphrase')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Create an account' })).toBeNull();
    expect(leaveFor).not.toHaveBeenCalled();
  });

  it('stays as it was everywhere else', async () => {
    signedOut(false);
    expect(await screen.findByLabelText('Passphrase')).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'Sign in with kolbxyz' })).toBeNull();
  });

  it('keeps the other sign-in for accounts that have nothing else to be linked with', async () => {
    signedOut(true, { enabled: true, displayName: 'Authelia' });
    expect(await screen.findByRole('link', { name: 'Continue with Authelia' })).toBeTruthy();
  });

  it('says why the last try came to nothing', async () => {
    signedOut(true, undefined, { ssoError: 'The kolbxyz account did not answer.' });
    expect((await screen.findByRole('alert')).textContent).toBe('The kolbxyz account did not answer.');
  });

  it('leaves at once for someone who pressed Open in their kolbxyz account', async () => {
    signedOut(true, undefined, { startNow: true });
    await waitFor(() => expect(leaveFor).toHaveBeenCalledWith(expect.stringMatching(/kolbxyz\/start/)));
  });
});

describe('arriving as someone Agro knows', () => {
  it('signs in without asking anything', async () => {
    const server = serverAsking(READY);
    const onSignedIn = vi.fn();
    render(<Arrival onSignedIn={onSignedIn} onGiveUp={noop} />);
    await waitFor(() => expect(onSignedIn).toHaveBeenCalledOnce());
    expect(getToken()).toBe(SESSION.token);
    expect(sent(server, '/session')).toHaveLength(1);
    expect(unlockPresence).not.toHaveBeenCalled();
  });

  it('ends the session this browser had before', async () => {
    const server = serverAsking(READY);
    localStorage.setItem('agro.token', 'old-token-0123456789abcdef');
    const onSignedIn = vi.fn();
    render(<Arrival onSignedIn={onSignedIn} onGiveUp={noop} />);
    await waitFor(() => expect(onSignedIn).toHaveBeenCalled());
    const ended = server.calls.filter((call) => /signOut/.test(call.query));
    expect(ended.map((call) => call.token)).toEqual(['Bearer old-token-0123456789abcdef']);
    expect(getToken()).toBe(SESSION.token);
  });

  it('goes back to the sign-in page when there is nobody to sign in', async () => {
    serverAsking(null, { [`${API}/arrival`]: refused(400, 'start_again') });
    const onGiveUp = vi.fn();
    render(<Arrival onSignedIn={noop} onGiveUp={onGiveUp} />);
    await waitFor(() => expect(onGiveUp).toHaveBeenCalledWith(expect.stringMatching(/start again/i)));
  });

  it.each([
    ['pending', /let you in/i],
    ['suspended', /suspended/i]
  ])('says that an account is %s', async (reason, words) => {
    const server = serverAsking({ step: 'blocked', reason, ...KOLB });
    render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    expect((await screen.findByRole('status')).textContent).toMatch(words);
    expect(sent(server, '/session')).toHaveLength(0);
  });
});

describe('arriving for the first time', () => {
  const link = async () => {
    fireEvent.click(await screen.findByRole('button', { name: 'Yes, bring my things over' }));
    type(screen.getByLabelText('Your username here'), 'kolb');
    type(screen.getByLabelText('Passphrase'), 'four-word-pass-phrase');
    press('Bring my things over');
  };

  it('brings over what was here before, and opens the vault with its passphrase', async () => {
    const server = serverAsking(FIRST, { [`${API}/link`]: { body: READY } });
    const onSignedIn = vi.fn();
    render(<Arrival onSignedIn={onSignedIn} onGiveUp={noop} />);
    expect((await screen.findByText(/Signed in with kolbxyz as/)).textContent).toContain('Kolb');
    await link();
    await waitFor(() => expect(onSignedIn).toHaveBeenCalledOnce());
    expect(sent(server, '/link')[0].variables).toEqual({ username: 'kolb', passphrase: 'four-word-pass-phrase' });
    expect(unlockPresence).toHaveBeenCalledWith('four-word-pass-phrase', SESSION.vaultSalt, SESSION.vaultKeyWrapped);
  });

  it('asks for the authenticator code only once the passphrase is right', async () => {
    const answers = [
      refused(401, 'Those credentials were not accepted'),
      refused(401, 'This account needs a code from its authenticator', { totpRequired: true }),
      { body: READY }
    ];
    const server = serverAsking(FIRST, { [`${API}/link`]: () => answers.shift() });
    const onSignedIn = vi.fn();
    render(<Arrival onSignedIn={onSignedIn} onGiveUp={noop} />);
    await link();
    expect((await screen.findByRole('alert')).textContent).toBe('Those credentials were not accepted');
    expect(screen.queryByLabelText(/Authenticator code/)).toBeNull();
    press('Bring my things over');
    type(await screen.findByLabelText(/Authenticator code/), '123456');
    press('Bring my things over');
    await waitFor(() => expect(onSignedIn).toHaveBeenCalled());
    expect(sent(server, '/link')[2].variables.totpCode).toBe('123456');
  });

  it('lets someone new in with one press, and no name to choose', async () => {
    const answers = [refused(409, 'already_linked'), { body: READY }];
    const server = serverAsking(FIRST, { [`${API}/create`]: () => answers.shift() });
    const onSignedIn = vi.fn();
    render(<Arrival onSignedIn={onSignedIn} onGiveUp={noop} />);
    fireEvent.click(await screen.findByRole('button', { name: 'No, I’m new here' }));
    expect((await screen.findByRole('alert')).textContent).toMatch(/another kolbxyz account/);
    press('No, I’m new here');
    await waitFor(() => expect(onSignedIn).toHaveBeenCalled());
    expect(sent(server, '/create').map((call) => call.variables)).toEqual([{}, {}]);
    expect(unlockPresence).not.toHaveBeenCalled();
  });

  it('never speaks of a second account', async () => {
    serverAsking(FIRST);
    const { container } = render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    fireEvent.click(await screen.findByRole('button', { name: 'Yes, bring my things over' }));
    expect(container.textContent).not.toMatch(/Agro account|\blink/i);
    press('Back');
    expect(container.textContent).not.toMatch(/Agro account|\blink/i);
  });

  it('has only one answer where the server takes nobody new', async () => {
    serverAsking({ ...FIRST, signupsOpen: false });
    render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    await screen.findByRole('button', { name: 'Yes, bring my things over' });
    expect(screen.queryByRole('button', { name: 'No, I’m new here' })).toBeNull();
  });

  it('does not offer to bring anything over to someone who came with the recovery code', async () => {
    serverAsking({ ...FIRST, canLink: false });
    render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    await screen.findByRole('button', { name: 'No, I’m new here' });
    expect(screen.queryByRole('button', { name: 'Yes, bring my things over' })).toBeNull();
    expect(screen.getByText(/passkey/)).toBeTruthy();
  });

  it('goes straight to the passphrase for someone who asked from inside', async () => {
    serverAsking(FIRST);
    sessionStorage.setItem('agro.bringing', 'beta');
    render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    expect((await screen.findByLabelText('Your username here')).value).toBe('beta');
  });
});

describe('connecting Wanda', () => {
  const WANDA = { step: 'connect-wanda', account: 'kolb', device: 'Pixel 9', ...KOLB };

  it.each([
    ['Connect Wanda', true, 'wanda://agro?code=abc&state=xyz'],
    ['Not now', false, 'wanda://agro?error=cancelled&state=xyz']
  ])('answers %s and goes back to it', async (button, allow, to) => {
    const server = serverAsking(WANDA, { [`${API}/wanda/answer`]: { body: { to } } });
    render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    expect(await screen.findByRole('heading', { name: 'Connect Wanda on this phone?' })).toBeTruthy();
    press(button);
    await waitFor(() => expect(leaveFor).toHaveBeenCalledWith(to));
    expect(sent(server, '/wanda/answer')[0].variables).toEqual({ allow });
    expect(screen.getByRole('link', { name: 'Open Wanda' }).getAttribute('href')).toBe(to);
    expect(getToken()).toBe('');
  });

  it('never opens anything but Wanda', async () => {
    serverAsking(WANDA, { [`${API}/wanda/answer`]: { body: { to: 'https://elsewhere.example' } } });
    render(<Arrival onSignedIn={noop} onGiveUp={noop} />);
    await screen.findByRole('heading', { name: 'Connect Wanda on this phone?' });
    press('Connect Wanda');
    expect(await screen.findByRole('alert')).toBeTruthy();
    expect(leaveFor).not.toHaveBeenCalled();
  });
});
