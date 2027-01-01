import { useCallback, useEffect, useState } from 'react';
import { gql } from '../api.js';
import Section from '../expressive/Section.jsx';
import { useSectionLink } from '../expressive/useSectionLink.js';
import DeviceGrid from './devices/DeviceGrid.jsx';
import SignIns from './devices/SignIns.jsx';
import Standing from './devices/Standing.jsx';
import { useSynced } from './devices/useSynced.js';
import WhatIsSynced from './devices/WhatIsSynced.jsx';
import BackupsTab from './BackupsTab.jsx';
import { askText, askYes, tell } from '../dialogs.js';
import { tr } from '../language/tr.js';

const APP_PASSWORDS_QUERY = `query Devices($user: String!) {
  appPasswords(userId: $user) { id label createdAt lastUsedAt }
}`;

const MINT_MUTATION = `mutation MintToken($user: String!, $label: String!) {
  createAppPassword(userId: $user, label: $label) { token label }
}`;

const REVOKE_MUTATION = `mutation Revoke($user: String!, $id: Int!) {
  revokeAppPassword(userId: $user, id: $id)
}`;

const RENAME_NODE = `mutation RenameNode($user: String!, $device: String!, $name: String!) {
  renameNode(userId: $user, deviceId: $device, petname: $name)
}`;

const REMOVE_NODE = `mutation RemoveNode($user: String!, $device: String!) {
  unregisterNode(userId: $user, deviceId: $device)
}`;

/**
 * Everything that belongs to the account's devices, on one page: the players themselves, what
 * they keep in step, the credentials they sign in with, and the backups they send. Each part is small, so they are shown
 * one under another rather than behind tabs. `#/devices/synced`, `#/devices/backups` and the old
 * `#/backups` scroll to their part.
 */
export default function DevicesTab({ username, nodes = [], onChanged, onUnauthorized }) {
  useSectionLink('devices', { backups: 'backups' });
  const synced = useSynced(onUnauthorized);
  const [appPasswords, setAppPasswords] = useState([]);
  const [busy, setBusy] = useState(null);
  const [notice, setNotice] = useState('');

  const load = useCallback(async () => {
    try {
      const res = await gql(APP_PASSWORDS_QUERY, { user: username });
      const body = await res.json();
      setAppPasswords(body?.data?.appPasswords ?? []);
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
    }
  }, [username, onUnauthorized]);

  useEffect(() => { void load(); }, [load]);

  async function pair(label) {
    try {
      const res = await gql(MINT_MUTATION, { user: username, label });
      const body = await res.json();
      if (body?.errors?.length) throw new Error(tr(body.errors[0].message));
      void load();
      return body?.data?.createAppPassword ?? null;
    } catch (e) {
      if (e.unauthorized) onUnauthorized?.();
      else void tell(tr('That did not work'), { text: e.message });
      return null;
    }
  }

  /**
   * Runs one change to a player and says if the server refused it. The list is not edited here:
   * it is re-read, so it shows what the server actually holds rather than what was asked for.
   */
  async function changePlayer(query, variables, done) {
    setNotice('');
    try {
      const res = await gql(query, { user: username, ...variables });
      const body = await res.json();
      if (body?.errors?.length) throw new Error(tr(body.errors[0].message));
      // Both mutations answer `false` when no such device was found.
      if (Object.values(body?.data ?? {})[0] !== true) throw new Error(tr('That device is no longer paired.'));
      setNotice(done);
      onChanged?.();
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
      else setNotice(err.message);
    }
  }

  async function renamePlayer(node) {
    const typed = await askText(tr('What should this device be called?'), { value: node.petname });
    const name = typed?.trim();
    if (!name || name === node.petname) return;
    await changePlayer(RENAME_NODE, { device: node.deviceId, name }, tr('Renamed to “{0}”.', name));
  }

  async function removePlayer(node) {
    const sure = await askYes(tr('Remove “{0}”?', node.petname), {
      text: tr('Its sign-in stays valid, so it can reconnect. Revoke it under Sign-ins to stop that.'),
      action: tr('Remove')
    });
    if (!sure) return;
    await changePlayer(REMOVE_NODE, { device: node.deviceId }, tr('Removed “{0}”.', node.petname));
  }

  async function revoke(device) {
    if (!(await askYes(tr('Revoke “{0}”?', device.label), { text: tr('That device is signed out at once.'), action: tr('Revoke') }))) return;
    setBusy(device.id);
    setNotice('');
    try {
      const res = await gql(REVOKE_MUTATION, { user: username, id: device.id });
      const body = await res.json();
      if (body?.errors?.length) throw new Error(tr(body.errors[0].message));
      setNotice(tr('Revoked “{0}”.', device.label));
      await load();
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
      else setNotice(err.message);
    } finally {
      setBusy(null);
    }
  }

  const told = new Map(synced?.devices.map((device) => [device.deviceId, device]));

  return (
    <>
      {notice && <div className="inline-notice" role="status">{notice}</div>}
      {synced && nodes.length > 0 && <Standing synced={synced} nodes={nodes} />}
      <Section id="players" title={tr('Players')}>
        <DeviceGrid nodes={nodes} synced={told} username={username} onRename={renamePlayer} onDelete={removePlayer} onPair={pair} />
      </Section>
      {synced && nodes.length > 0 && (
        <Section id="synced" title={tr('What is synced')}>
          <WhatIsSynced synced={synced} />
        </Section>
      )}
      <Section id="keys" title={tr('Sign-ins')}>
        <SignIns appPasswords={appPasswords} busy={busy} onRevoke={revoke} />
      </Section>
      <Section id="backups" title={tr('Backups')}>
        <BackupsTab onUnauthorized={onUnauthorized} />
      </Section>
    </>
  );
}
