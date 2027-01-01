import { History, KeyRound, ListMusic, Lock, Play, Server, Settings, Shield } from 'lucide-react';
import { ago } from '../vault/sections.js';
import { many, tr } from '../../language/tr.js';

const latest = (dates) => dates.filter(Boolean).sort().at(-1);

function Row({ icon: Icon, name, more, locked }) {
  return (
    <li className="synced-row">
      <Icon size={22} className="quiet-icon" />
      <span className="synced-text">
        <span className="key-label">{name}</span>
        {more && <span className="key-sub">{more}</span>}
      </span>
      {locked && <span className="synced-lock"><Lock size={13} />{tr('Locked')}</span>}
    </li>
  );
}

/**
 * What every device of the account shares, how fresh it is, what is locked before it leaves a
 * device, and what stays on each one. `synced` is what `useSynced` was told.
 */
export default function WhatIsSynced({ synced }) {
  const { devices, plays, playlists, settings, keepsBackups } = synced;
  const backupAt = latest(devices.map((device) => device.lastBackupAt));
  const heardAt = latest(devices.map((device) => device.lastHeard?.at));
  const sealed = devices.some((device) => device.lastHeard?.encryptedPayload);

  return (
    <div className="synced">
      <ul className="card synced-rows">
        <Row icon={Play} name={tr('What is playing')} more={heardAt && ago(heardAt)} locked={sealed} />
        <Row icon={History} name={many(plays.count, '{0} play', '{0} plays')} more={plays.at && ago(plays.at)} />
        <Row icon={ListMusic} name={many(playlists.count, '{0} playlist', '{0} playlists')} more={playlists.at && ago(playlists.at)} />
        {settings && <Row icon={Settings} name={tr('Settings of your apps')} more={ago(settings.at)} />}
        {settings?.hasServerUrl && <Row icon={Server} name={tr('The address of your music server')} locked />}
        {keepsBackups && backupAt && <Row icon={Shield} name={tr('Backups')} more={ago(backupAt)} locked />}
      </ul>
      <ul className="card synced-rows">
        <Row icon={KeyRound} name={tr('The password of your music server')} more={tr('Stays on each device')} />
      </ul>
    </div>
  );
}
