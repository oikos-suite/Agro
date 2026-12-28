import { useState } from 'react';
import { Music2 } from 'lucide-react';
import Globe from './Globe.jsx';

const calm = () => !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;

/** The dance, as on the website: `sheet` holds its 24 poses, which stage.css steps through while the
    whole animal hops on the beat. The still picture hops alone until they are there, or without any. */
function Dance({ still, sheet }) {
  const [ready, setReady] = useState(false);
  // Shown once it is unpacked, so that the animal never blinks out of sight. A lost sheet leaves the still.
  const show = ({ currentTarget }) => currentTarget.decode().then(() => setReady(true), () => {});
  return (
    <span className="dance">
      {!ready && <img src={still} alt="" draggable="false" referrerPolicy="no-referrer" />}
      {sheet && <span className="poses"><img src={sheet} onLoad={show} alt="" draggable="false" /></span>}
    </span>
  );
}

/**
 * An animal dancing on its planet, and the planet wearing the record that plays as its ring. All of
 * it holds still when the music pauses or the system asks for less motion: `dancer` is the still
 * picture, `dance` the sheet of poses.
 */
export default function PlanetStage({ dancer, dance, planet, artwork, playing, record }) {
  return (
    <div className={`planet-stage ${playing ? 'is-playing' : ''}`}>
      {planet && <Globe planet={planet} artwork={artwork} playing={!!playing} record={!!record} />}
      {/* The key starts the hop, its shadow and the poses together, on the same beat. */}
      <span className="dancer" key={dancer}>
        {dancer && (playing && !calm()
          ? <Dance still={dancer} sheet={dance} />
          : <img src={dancer} alt="" draggable="false" referrerPolicy="no-referrer" />)}
      </span>
      {playing && <span className="notes" aria-hidden="true"><Music2 /><Music2 /><Music2 /></span>}
    </div>
  );
}
