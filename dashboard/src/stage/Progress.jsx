import { formatDuration } from '../api.js';
import { useProgress } from './useNowPlaying.js';

/** Elapsed, line, total. The line moves on its own between two answers from the server. */
export default function Progress({ handoff, total }) {
  const { fill, clock } = useProgress(handoff);
  return (
    <div className="now-progress">
      <span className="time-display" ref={clock}>{formatDuration(Math.floor(handoff.positionMs / 1000))}</span>
      <div className="now-progress-track"><div className="now-progress-fill" ref={fill} /></div>
      <span className="time-display">{total}</span>
    </div>
  );
}
