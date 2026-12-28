import { useEffect, useRef } from 'react';
import { formatDuration } from '../api.js';

/**
 * What the session shows, ready to draw, for the bar and for the stage alike. A sealed handoff's
 * plain fields are a placeholder: opened with this tab's key they are real, otherwise they are not
 * shown and the session can be unlocked from here.
 */
export function describeSession(handoff, nodes) {
  const sealed = !!handoff.encryptedPayload;
  const locked = sealed && !handoff.opened;
  const node = nodes.find((n) => n.deviceId === handoff.deviceId);
  return {
    sealed,
    locked,
    playing: handoff.isPlaying,
    title: locked ? 'Private session' : (handoff.title || 'Nothing playing'),
    artist: locked ? '' : handoff.artist,
    album: locked ? '' : handoff.album,
    artwork: locked ? '' : handoff.artworkUrl,
    device: node?.petname || handoff.deviceId,
    onPhone: !!node?.clientType?.toLowerCase().includes('wanda'),
    total: handoff.durationMs > 0 ? formatDuration(Math.floor(handoff.durationMs / 1000)) : '--:--'
  };
}

/**
 * Keeps the elapsed time right between two polls, straight on its element. It wakes once a second,
 * when the text changes; the line beside it is moved by CSS alone.
 */
export function useClock({ positionMs, durationMs, isPlaying }) {
  const clock = useRef(null);

  useEffect(() => {
    const started = Date.now();
    let timer = 0;

    const draw = () => {
      const now = isPlaying ? Math.min(positionMs + Date.now() - started, durationMs || Infinity) : positionMs;
      clock.current.textContent = formatDuration(Math.floor(now / 1000));
      if (isPlaying && !(now >= durationMs && durationMs > 0)) timer = setTimeout(draw, 1000 - (now % 1000));
    };
    draw();
    return () => clearTimeout(timer);
  }, [positionMs, durationMs, isPlaying]);

  return clock;
}
