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
 * Moves the progress line and its clock between two polls, straight on the elements: a state change
 * a frame would render the whole page sixty times a second.
 */
export function useProgress({ positionMs, durationMs, isPlaying }) {
  const fill = useRef(null);
  const clock = useRef(null);

  useEffect(() => {
    const started = Date.now();
    let frame = 0;

    const draw = () => {
      const now = isPlaying ? Math.min(positionMs + Date.now() - started, durationMs || Infinity) : positionMs;
      const text = formatDuration(Math.floor(now / 1000));
      if (clock.current && clock.current.textContent !== text) clock.current.textContent = text;
      if (fill.current) fill.current.style.width = durationMs > 0 ? `${Math.min(100, (now / durationMs) * 100)}%` : '0%';
      if (isPlaying) frame = requestAnimationFrame(draw);
    };
    draw();
    return () => cancelAnimationFrame(frame);
  }, [positionMs, durationMs, isPlaying]);

  return { fill, clock };
}
