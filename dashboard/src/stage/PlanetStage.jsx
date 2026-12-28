import { useEffect, useState } from 'react';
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
 * An animal dancing on its planet, and the planet wearing the record that plays as its ring. Without
 * music the planet holds still and the animal lies down to sleep. `dancer` is its picture standing,
 * `dance` its sheet of poses, `asleep` its picture lying down; one that has none just stands there.
 */
export default function PlanetStage({ dancer, dance, asleep, planet, artwork, playing, record }) {
  const sleeps = !playing && !!asleep;
  // Both are at hand before the music changes, so that the animal never blinks out of sight.
  useEffect(() => {
    for (const url of [dancer, asleep]) if (url) new Image().src = url;
  }, [dancer, asleep]);

  return (
    <div className={`planet-stage ${playing ? 'is-playing' : ''}`}>
      {planet && <Globe planet={planet} artwork={artwork} playing={!!playing} record={!!record} />}
      {/* The key starts the hop, its shadow and the poses together, on the same beat. */}
      <span className={`dancer ${sleeps ? 'is-asleep' : ''}`} key={dancer}>
        {dancer && (playing && !calm()
          ? <Dance still={dancer} sheet={dance} />
          : <img src={sleeps ? asleep : dancer} alt="" draggable="false" referrerPolicy="no-referrer" />)}
      </span>
      {sleeps && <span className="snores" aria-hidden="true"><i>z</i><i>z</i><i>z</i></span>}
      {playing && <span className="notes" aria-hidden="true"><Music2 /><Music2 /><Music2 /></span>}
    </div>
  );
}
