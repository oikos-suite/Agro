import { useCallback, useEffect, useState } from 'react';
import { getToken, gql } from '../api.js';
import { meetCircle } from '../friends/people.js';
import { beforeAsking, follow } from '../language/language.js';
import { tr } from '../language/tr.js';
import { stillPlaying } from '../stage/useNowPlaying.js';
import { openPresence } from '../vault.js';

const POLL_MS = 4000;

/** Who is signed in, their devices and where they left off. The server knows whose token it is. */
const ACCOUNT = `query Account {
  me { username role }
  kolbxyzSignIn { language }
  activeNodes { deviceId clientType petname isOnline lastSeenAt lanAddress currentTrack }
  playbackHandoff { trackTitle artistName albumName artworkUrl positionMs durationMs isPlaying updatedAt deviceId encryptedPayload }
}`;

async function readHandoff(handoff, now) {
  // A sealed handoff's plain columns are a placeholder; the real ones are inside.
  const opened = await openPresence(handoff.encryptedPayload);
  return {
    title: opened?.trackTitle || handoff.trackTitle || tr('Idle'),
    artist: opened?.artistName || handoff.artistName || '',
    album: opened?.albumName || handoff.albumName || '',
    artworkUrl: opened?.artworkUrl || handoff.artworkUrl || '',
    opened: !!opened,
    positionMs: handoff.positionMs || 0,
    durationMs: handoff.durationMs || 0,
    isPlaying: stillPlaying(handoff, now),
    deviceId: handoff.deviceId || 'fleet',
    encryptedPayload: handoff.encryptedPayload || null
  };
}

/**
 * The account behind the token this browser holds, asked again every few seconds. `onAnswered` is
 * called when the server knows it, and `onUnauthorized` when it does not.
 */
export function useAccount({ onAnswered, onUnauthorized }) {
  const [username, setUsername] = useState('');
  const [role, setRole] = useState('');
  const [nodes, setNodes] = useState([]);
  // Nothing is playing until the server says so; the now-playing bar shows its own idle text.
  const [lastHandoff, setLastHandoff] = useState(null);

  const poll = useCallback(async () => {
    if (!getToken()) return;
    try {
      const askedAt = beforeAsking();
      const res = await gql(ACCOUNT);
      if (!res.ok) return;
      const data = (await res.json())?.data;
      if (!data?.me) return;

      setUsername(data.me.username);
      setRole(data.me.role || 'member');
      await follow(data.kolbxyzSignIn?.language, askedAt);
      if (data.activeNodes) setNodes(data.activeNodes);
      if (data.playbackHandoff) {
        const now = Date.parse(res.headers.get('Date')) || Date.now();
        setLastHandoff(await readHandoff(data.playbackHandoff, now));
      }
      onAnswered();
    } catch (err) {
      if (err.unauthorized) onUnauthorized();
    }
  }, [onAnswered, onUnauthorized]);

  useEffect(() => {
    // With the first question rather than after its answer: they are about to be drawn.
    if (getToken()) void meetCircle();
    void poll();
    const interval = setInterval(poll, POLL_MS);
    return () => clearInterval(interval);
  }, [poll]);

  return { username, role, nodes, lastHandoff, poll };
}
