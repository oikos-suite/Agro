import { useEffect, useRef, useState } from 'react';
import { danceOf } from '../friends/look.js';
import { usePerson } from '../friends/people.js';
import { tr } from '../language/tr.js';
import Dancer from './Dancer.jsx';
import Friend from './Friend.jsx';
import Ground from './Ground.jsx';
import NowWords from './NowWords.jsx';
import { describeSession } from './useNowPlaying.js';

/** In pixels: how far from the middle the first friend stands, the room each takes, and the narrowest
    page where they stand around the person at all. */
const FIRST = 290;
const EACH = 160;
const NARROW = 940;

/** How many friends stand on each side of the person: none on a phone, where they come in a row in front. */
function useSides(scene) {
  const [sides, setSides] = useState(0);
  useEffect(() => {
    const watcher = new ResizeObserver(([{ contentRect: { width } }]) => {
      setSides(width < NARROW ? 0 : Math.min(4, Math.floor((width / 2 - FIRST + EACH / 2) / EACH)));
    });
    watcher.observe(scene.current);
    return () => watcher.disconnect();
  }, [scene]);
  return sides;
}

/** Whoever listens now stands nearest, then whoever listened last, then whoever keeps it private. */
const byNearness = (a, b) => !!b.nowPlaying?.isPlaying - !!a.nowPlaying?.isPlaying
  || b.profile.showNowPlaying - a.profile.showNowPlaying
  || Date.parse(b.nowPlaying?.updatedAt ?? 0) - Date.parse(a.nowPlaying?.updatedAt ?? 0);

/** The nearest on the right, the next on the left, and so on outwards. */
const placeOf = (nth) => ({ '--nth': nth, '--x': `${(nth % 2 ? -1 : 1) * (FIRST + EACH * Math.floor(nth / 2))}px` });

/**
 * The home: the top of the person's own planet. They dance on it in front of the cover of what they
 * listen to, and their friends stand around them, each in front of theirs, or asleep.
 */
export default function Scene({ username, handoff, nodes, friends, onUnlocked, children }) {
  const { name, look } = usePerson(username);
  const scene = useRef(null);
  const sides = useSides(scene);
  const session = handoff && describeSession(handoff, nodes);
  const near = [...friends].sort(byNearness);
  const around = near.slice(0, sides * 2);
  const inFront = near.slice(sides * 2);

  return (
    <section ref={scene} id="section-friends" className="scene" aria-label={tr('Now playing')}>
      {look && <Ground planet={look.planet.name} />}
      {children}
      <div className="spot-me">
        <Dancer look={look} dance={look && danceOf(look)} artwork={session?.artwork} playing={!!session?.playing} />
      </div>
      {around.length > 0 && (
        <ul className="around" aria-label={tr('Friends')}>
          {around.map((friend, nth) => <Friend key={friend.profile.username} {...friend} place={placeOf(nth)} />)}
        </ul>
      )}
      <NowWords name={name} handoff={handoff} session={session} onUnlocked={onUnlocked} />
      {inFront.length > 0 && (
        <ul className="in-front" aria-label={tr('Friends')}>
          {inFront.map((friend) => <Friend key={friend.profile.username} {...friend} />)}
        </ul>
      )}
    </section>
  );
}
