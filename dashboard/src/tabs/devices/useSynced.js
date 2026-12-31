import { useEffect, useState } from 'react';
import { gql } from '../../api.js';
import { openPresence } from '../../vault.js';

const SYNCED = `query Synced {
  synced {
    devices { deviceId tracks lastBackupAt lastHeard { trackTitle artistName at encryptedPayload } }
    plays { count at }
    playlists { count at }
    settings { at hasServerUrl }
    keepsBackups
  }
}`;

const EVERY_MS = 30_000;

/** A sealed session names nothing here, unless this tab holds the key that opens it. */
async function read(device) {
  const heard = device.lastHeard;
  const opened = heard && (await openPresence(heard.encryptedPayload));
  if (!opened) return device;
  return { ...device, lastHeard: { ...heard, trackTitle: opened.trackTitle, artistName: opened.artistName } };
}

/** What this account keeps in step between its devices, or null until the server has said. */
export function useSynced(onUnauthorized) {
  const [synced, setSynced] = useState(null);

  useEffect(() => {
    async function load() {
      try {
        const now = (await (await gql(SYNCED)).json())?.data?.synced;
        if (now) setSynced({ ...now, devices: await Promise.all(now.devices.map(read)) });
      } catch (err) {
        // Cut off, the page keeps what it last knew.
        if (err.unauthorized) onUnauthorized?.();
      }
    }
    void load();
    const timer = setInterval(load, EVERY_MS);
    return () => clearInterval(timer);
  }, [onUnauthorized]);

  return synced;
}
