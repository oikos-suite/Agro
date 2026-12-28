import { formatDuration } from '../api.js';
import { useClock } from './useNowPlaying.js';

/**
 * Elapsed, line, total. The line moves on its own between two answers from the server: an animation
 * as long as the song, started where the song is.
 */
export default function Progress({ handoff, total }) {
  const clock = useClock(handoff);
  const { positionMs, durationMs, isPlaying } = handoff;
  const along = durationMs > 0 ? {
    animationDuration: `${durationMs}ms`,
    animationDelay: `-${positionMs}ms`,
    animationPlayState: isPlaying ? 'running' : 'paused'
  } : { animation: 'none' };
  return (
    <div className="now-progress">
      <span className="time-display" ref={clock}>{formatDuration(Math.floor(positionMs / 1000))}</span>
      <div className="now-progress-track">
        {/* A new position is a new line: a running animation would add the time it already ran. */}
        <div key={`${positionMs} ${durationMs} ${isPlaying}`} className="now-progress-fill" style={along} />
      </div>
      <span className="time-display">{total}</span>
    </div>
  );
}
