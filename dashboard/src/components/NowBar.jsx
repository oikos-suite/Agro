import { Disc3, Lock, Smartphone, Terminal } from 'lucide-react';
import Progress from '../stage/Progress.jsx';
import { describeSession } from '../stage/useNowPlaying.js';
import NowBarUnlock from './NowBarUnlock.jsx';
import { tr } from '../language/tr.js';

/** The player, as a line at the foot of every page but the home, which shows the same things larger. */
export default function NowBar({ lastHandoff, nodes, onUnlocked }) {
  const session = describeSession(lastHandoff, nodes);

  return (
    <footer className={`modern-now-bar ${session.playing ? 'is-playing' : ''}`}>
      <div className="now-bar-media">
        <span className="now-bar-cover">
          {session.artwork ? <img src={session.artwork} alt="" className="now-bar-art" /> : <Disc3 size={24} />}
        </span>
        <div className="now-bar-info">
          <div className="now-bar-track-title">{session.title}</div>
          <div className="now-bar-subtext">
            {session.artist && <span className="now-bar-artist">{session.artist}</span>}
            {session.album && <span className="now-bar-album">{session.album}</span>}
          </div>
        </div>
      </div>

      <Progress handoff={lastHandoff} total={session.total} />

      <div className="now-bar-meta-right">
        {session.locked && <NowBarUnlock onUnlocked={onUnlocked} />}
        {session.sealed && <span className="now-device" title={tr('End-to-end encrypted')}><Lock size={15} />{tr('Private')}</span>}
        <span className="now-device">
          {session.onPhone ? <Smartphone size={16} /> : <Terminal size={16} />}
          {session.device}
        </span>
      </div>
    </footer>
  );
}
