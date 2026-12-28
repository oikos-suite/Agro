import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { answerDialog, stubDialogs } from './test/dialogs.js';
import { installFakeServer } from './test/fakeServer.js';
import AccountSettingsTab from './tabs/AccountSettingsTab.jsx';
import BackupsTab from './tabs/BackupsTab.jsx';
import DevicesTab from './tabs/DevicesTab.jsx';
import LibraryOverview from './tabs/LibraryOverview.jsx';
import PlaylistDetail from './tabs/PlaylistDetail.jsx';

stubDialogs();
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const noop = () => {};
const press = (name) => fireEvent.click(screen.getByRole('button', { name }));
const sent = (server, field) => server.calls.find((call) => new RegExp(`\\b${field}\\b`).test(call.query))?.variables;

/** Nothing leaves until the question is answered, and only then with what was typed. */
describe('a device', () => {
  const nodes = [{ deviceId: 'd1', clientType: 'wanda', petname: 'Pocket', isOnline: true, currentTrack: 'Slow Tide' }];
  const appPasswords = [{ id: 7, label: 'Old laptop', createdAt: '2026-11-01T00:00:00Z', lastUsedAt: null }];
  const open = (graphql) => {
    const server = installFakeServer({ graphql: { appPasswords, ...graphql } });
    render(<DevicesTab username="me" nodes={nodes} onChanged={noop} onUnauthorized={noop} />);
    return server;
  };

  it('takes the name typed', async () => {
    const server = open({ renameNode: true });
    press('Rename');
    await answerDialog(/save|rename|ok/i, ' Kitchen ');
    expect(await screen.findByText('Renamed to “Kitchen”.')).toBeTruthy();
    expect(sent(server, 'renameNode')).toEqual({ user: 'me', device: 'd1', name: 'Kitchen' });
  });

  it('stays when the question is cancelled, and goes when it is confirmed', async () => {
    const server = open({ unregisterNode: true });
    press('Remove');
    await answerDialog('Cancel');
    expect(server.asked('unregisterNode')).toBe(false);
    press('Remove');
    await answerDialog('Remove');
    expect(await screen.findByText('Removed “Pocket”.')).toBeTruthy();
  });

  it('says so when the server no longer knows it', async () => {
    open({ unregisterNode: false });
    press('Remove');
    await answerDialog('Remove');
    expect(await screen.findByText('That device is no longer on this account.')).toBeTruthy();
  });

  it('loses its sign-in once that is confirmed', async () => {
    const server = open({ revokeAppPassword: true });
    fireEvent.click(await screen.findByRole('button', { name: /Revoke/ }));
    await answerDialog('Revoke');
    expect(await screen.findByText('Revoked “Old laptop”.')).toBeTruthy();
    expect(sent(server, 'revokeAppPassword')).toEqual({ user: 'me', id: 7 });
  });
});

describe('a backup', () => {
  it('is deleted only once that is confirmed', async () => {
    const server = installFakeServer({
      graphql: {
        vaultBackups: [{ id: 'b1', createdAt: '2026-11-01T00:00:00Z', deviceId: 'd1', deviceName: 'Pocket', appVersion: '1.0', sealedBytes: 2048, includesAccounts: false, sections: [] }],
        vaultLimits: { keepPerAccount: 3, maxSealedBytes: 1048576 },
        deleteVaultBackup: true
      }
    });
    const { container } = render(<BackupsTab onUnauthorized={noop} />);
    expect(await screen.findByText('1 of 3 kept')).toBeTruthy();
    expect(container.querySelectorAll('.pip-on')).toHaveLength(1);
    expect(container.querySelectorAll('.pip-off')).toHaveLength(2);
    press('Delete');
    await answerDialog('Cancel');
    expect(server.asked('deleteVaultBackup')).toBe(false);
    press('Delete');
    await answerDialog('Delete');
    await waitFor(() => expect(sent(server, 'deleteVaultBackup')).toEqual({ id: 'b1' }));
    await waitFor(() => expect(screen.queryByRole('button', { name: 'Delete' })).toBeNull());
  });
});

describe('the account', () => {
  it('deletes the listening history only once that is confirmed', async () => {
    const server = installFakeServer({ graphql: { purgeScrobbles: { purgedCount: 12, success: true } } });
    render(<AccountSettingsTab username="me" onUnauthorized={noop} />);
    press(/history|purge|delete/i);
    await answerDialog('Cancel');
    expect(server.asked('purgeScrobbles')).toBe(false);
    press(/history|purge|delete/i);
    await answerDialog('Delete it');
    expect(await screen.findByText(/purged 12 scrobbles/)).toBeTruthy();
    expect(sent(server, 'purgeScrobbles')).toEqual({ userId: 'me', year: null });
  });

  it('turns two-factor sign-in off with a code and a yes', async () => {
    const server = installFakeServer({ graphql: { hasTotp: true, disableTotp: true } });
    render(<AccountSettingsTab username="me" onUnauthorized={noop} />);
    fireEvent.click(await screen.findByRole('button', { name: 'Turn off 2FA' }));
    expect(screen.getByText(/Enter a current code/)).toBeTruthy();
    fireEvent.change(screen.getByPlaceholderText('Current code'), { target: { value: '123456' } });
    press('Turn off 2FA');
    await answerDialog('Turn it off');
    expect(await screen.findByText('Two-factor authentication is off.')).toBeTruthy();
    expect(sent(server, 'disableTotp')).toEqual({ code: '123456' });
  });
});

describe('a playlist', () => {
  it('is made with the name typed, and opened', async () => {
    const server = installFakeServer({
      graphql: { playlists: [], followedPlaylists: { playlists: [], revokedIds: [] }, libraryBrowse: [], createPlaylist: { id: 'p9' } }
    });
    const onOpenPlaylist = vi.fn();
    render(<LibraryOverview username="me" onOpenPlaylist={onOpenPlaylist} onUnauthorized={noop} />);
    press(/New playlist/);
    await answerDialog('Create', 'Dvořák, slowly');
    await waitFor(() => expect(onOpenPlaylist).toHaveBeenCalledWith('p9'));
    expect(sent(server, 'createPlaylist')).toEqual({ t: 'Dvořák, slowly' });
  });

  it('is deleted once that is confirmed, and leads back to the library', async () => {
    const server = installFakeServer({
      graphql: {
        playlist: {
          id: 'p1', userId: 'me', title: 'Mix', description: '', visibility: 'PRIVATE', editAccess: 'OFF', myRole: 'OWNER',
          isFollowing: false, revision: 1, itemCount: 0, totalDurationMs: 0, updatedAt: '2026-11-01T00:00:00Z', items: []
        },
        deletePlaylist: true
      }
    });
    const onBack = vi.fn();
    render(<PlaylistDetail id="p1" me="me" onBack={onBack} onUnauthorized={noop} />);
    fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    await answerDialog('Delete');
    await waitFor(() => expect(onBack).toHaveBeenCalled());
    expect(sent(server, 'deletePlaylist')).toEqual({ id: 'p1' });
  });
});
