import { Music2 } from 'lucide-react';
import { pictureOf, sleepOf } from '../friends/look.js';
import PlanetStage from './PlanetStage.jsx';

/**
 * Somebody on the ground: the cover they listen to, standing like a sign, and their animal dancing in
 * front of it, or asleep once the music stops. `artwork` is empty for a song without a cover, and
 * undefined when there is no song. `awake` is for somebody who keeps what they do to themselves.
 */
export default function Dancer({ look, dance, artwork, playing, awake = false }) {
  return (
    <span className="spot">
      {artwork !== undefined && (
        <span className="spot-cover">{artwork ? <img key={artwork} src={artwork} alt="" draggable="false" /> : <Music2 />}</span>
      )}
      <PlanetStage dancer={look && pictureOf(look, 'dance')} dance={dance} asleep={look && !awake && sleepOf(look)} playing={playing} />
    </span>
  );
}
