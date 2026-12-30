import { Lock, Smartphone, Terminal } from 'lucide-react';
import NowBarUnlock from '../components/NowBarUnlock.jsx';
import Progress from './Progress.jsx';
import { tr } from '../language/tr.js';

/** What the person listens to and where, at their feet, or a word of welcome before anything has played. */
export default function NowWords({ name, handoff, session, onUnlocked }) {
  if (!session) {
    return (
      <div className="now-words">
        <h1 className="now-title">{name ? tr('Hi, {0}!', name) : tr('Hi!')}</h1>
        <p className="now-artist">{tr('Play something in Wanda or Wander and it shows up here.')}</p>
      </div>
    );
  }

  return (
    <div className="now-words">
      <h1 className="now-title">{session.title}</h1>
      <p className="now-artist">{session.locked ? tr('Only your devices can read this one.') : session.artist}</p>
      <Progress handoff={handoff} total={session.total} />
      <p className="now-where">
        {session.onPhone ? <Smartphone size={16} /> : <Terminal size={16} />}
        {session.device}
        {session.sealed && <span className="now-sealed" title={tr('End-to-end encrypted')}><Lock size={15} />{tr('Private')}</span>}
      </p>
      {session.locked && <NowBarUnlock onUnlocked={onUnlocked} />}
    </div>
  );
}
