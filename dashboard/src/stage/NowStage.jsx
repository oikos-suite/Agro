import { Lock, Smartphone, Terminal } from 'lucide-react';
import { danceOf, pictureOf, sleepOf } from '../friends/look.js';
import { usePerson } from '../friends/people.js';
import NowBarUnlock from '../components/NowBarUnlock.jsx';
import PlanetStage from './PlanetStage.jsx';
import Progress from './Progress.jsx';
import { describeSession } from './useNowPlaying.js';
import { tr } from '../language/tr.js';

/** The Social page's own half: who you are, and what you are listening to. */
export default function NowStage({ username, handoff, nodes, onUnlocked }) {
  const { name, look } = usePerson(username);
  const session = handoff && describeSession(handoff, nodes);

  return (
    <section className="now-stage" aria-label={tr('Now playing')}>
      <PlanetStage dancer={look && pictureOf(look, 'dance')} dance={look && danceOf(look)} asleep={look && sleepOf(look)} planet={look?.planet.name} artwork={session?.artwork} playing={!!session?.playing} record={!!session} />
      {session ? (
        <div className="now-words">
          <h1 className="now-title">{session.title}</h1>
          <p className="now-artist">
            {session.artist || (session.locked ? tr('Only your devices can read this one.') : '')}
          </p>
          <Progress handoff={handoff} total={session.total} />
          <div className="now-foot">
            <span className="now-device">
              {session.onPhone ? <Smartphone size={16} /> : <Terminal size={16} />}
              {session.device}
            </span>
            {session.sealed && <span className="now-device" title={tr('End-to-end encrypted')}><Lock size={15} />{tr('Private')}</span>}
            {session.locked && <NowBarUnlock onUnlocked={onUnlocked} />}
          </div>
        </div>
      ) : (
        <div className="now-words">
          <h1 className="now-title">{name ? tr('Hi, {0}!', name) : tr('Hi!')}</h1>
          <p className="now-artist">{tr('Play something in Wanda or Wander and it shows up here.')}</p>
        </div>
      )}
    </section>
  );
}
