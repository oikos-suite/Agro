import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import AddTracksPanel from './components/library/AddTracksPanel.jsx';
import NowBarUnlock from './components/NowBarUnlock.jsx';
import DeviceGrid from './tabs/devices/DeviceGrid.jsx';
import AddFriend from './tabs/social/AddFriend.jsx';
import { installFakeServer } from './test/fakeServer.js';

afterEach(cleanup);

const noop = () => {};
const typingIn = (placeholder) => expect(document.activeElement).toBe(screen.getByPlaceholderText(placeholder));

/** Whoever opens one of these wants to type in it, whether they came with a mouse, a finger or a keyboard. */
describe('a form that has just been opened', () => {
  it('takes the passphrase of a private session at once', () => {
    render(<NowBarUnlock onUnlocked={noop} />);
    fireEvent.click(screen.getByRole('button', { name: 'Unlock' }));
    typingIn('Passphrase or vault code');
  });

  it('takes the name of a new device at once', () => {
    render(<DeviceGrid nodes={[]} username="me" onRename={noop} onDelete={noop} onPair={noop} />);
    fireEvent.click(screen.getByRole('button', { name: 'Pair a device' }));
    typingIn('Living room laptop');
  });

  it('searches the library at once', () => {
    render(<AddTracksPanel username="me" onAdd={noop} onClose={noop} />);
    typingIn('Search your library');
  });

  it("takes a friend's name at once", () => {
    installFakeServer({ graphql: { me: { username: 'ada', role: 'member' } } });
    render(<AddFriend username="ada" />);
    typingIn('Username or friend code');
  });
});
