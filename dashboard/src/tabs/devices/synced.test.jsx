import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen, within } from '@testing-library/react';
import { installFakeServer } from '../../test/fakeServer.js';
import DevicesTab from '../DevicesTab.jsx';

const ago = (days) => new Date(Date.now() - days * 86_400_000 - 1000).toISOString();
const phone = { deviceId: 'p', petname: 'Pocket', clientType: 'wanda', isOnline: false, lastSeenAt: ago(3), currentTrack: null };
const laptop = { deviceId: 'l', petname: 'Desk', clientType: 'wander', isOnline: true, lastSeenAt: ago(0), currentTrack: null };
const told = (more = {}) => ({ deviceId: 'p', tracks: 1204, lastBackupAt: ago(2), lastHeard: { trackTitle: 'Slow Tide', artistName: 'Marlow Quay', at: ago(3), encryptedPayload: null }, ...more });
const synced = (more = {}) => ({
  devices: [told()], plays: { count: 8412, at: ago(0) }, playlists: { count: 1, at: ago(5) },
  settings: { at: ago(6), hasServerUrl: true }, keepsBackups: true, ...more
});

function open(it, nodes = [phone, laptop]) {
  installFakeServer({ graphql: { synced: it, appPasswords: [] } });
  render(<DevicesTab username="kolb" nodes={nodes} />);
}
const tile = (name) => screen.getByText(name).closest('.device-tile');

afterEach(cleanup);

describe('what is synced', () => {
  it('says what each device last told', async () => {
    open(synced());
    expect(await within(tile('Pocket')).findByText('Slow Tide')).toBeTruthy();
    expect(tile('Pocket').textContent).toMatch(/3 days ago.*1,204 songs.*Backed up 2 days ago/);
    expect(tile('Desk').textContent).toMatch(/online/);
  });

  it('counts what they all share, and says what is locked', async () => {
    open(synced());
    const row = async (name) => (await screen.findByText(name)).closest('li');
    expect((await row('8,412 plays')).textContent).toContain('just now');
    expect((await row('1 playlist')).textContent).not.toContain('Locked');
    expect((await row('The address of your music server')).textContent).toContain('Locked');
    expect((await row('What is playing')).textContent).not.toContain('Locked');
    expect((await row('The password of your music server')).textContent).toContain('Stays on each device');
    expect(screen.getByText('Everything is up to date')).toBeTruthy();
  });

  it('says that a sealed session is locked', async () => {
    open(synced({ devices: [told({ lastHeard: { ...told().lastHeard, encryptedPayload: 'sealed' } })] }));
    expect((await screen.findByText('What is playing')).closest('li').textContent).toContain('Locked');
  });

  it.each([
    [null, /no backup yet/],
    [ago(41), /The last backup was 41 days ago/]
  ])('leads to the backups when they are behind', async (lastBackupAt, words) => {
    open(synced({ devices: [told({ lastBackupAt })] }));
    expect((await screen.findByRole('link', { name: words })).getAttribute('href')).toBe('#/devices/backups');
  });

  it('asks for no backup where there can be none', async () => {
    open(synced({ devices: [], keepsBackups: false }));
    expect(await screen.findByText('Everything is up to date')).toBeTruthy();
    cleanup();
    open(synced({ devices: [] }), [laptop]);
    expect(await screen.findByText('Everything is up to date')).toBeTruthy();
  });

  it('says nothing before there is a device', async () => {
    open(synced({ devices: [] }), []);
    await screen.findByText('Pair a device');
    expect(screen.queryByText('What is synced')).toBeNull();
  });
});
