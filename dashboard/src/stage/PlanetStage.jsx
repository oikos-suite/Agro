import { Music2 } from 'lucide-react';
import Globe from './Globe.jsx';

/**
 * An animal dancing on its planet, and the planet wearing the record that plays as its ring. All of
 * it holds still when the music pauses or the system asks for less motion: `dancer` is the still
 * picture, `dance` the moving one.
 */
export default function PlanetStage({ dancer, dance, planet, artwork, playing, record }) {
  return (
    <div className={`planet-stage ${playing ? 'is-playing' : ''}`}>
      {planet && <Globe planet={planet} artwork={artwork} playing={!!playing} record={!!record} />}
      <span className="dancer">
        {dancer && (
          <picture>
            {playing && dance && <source type="image/avif" srcSet={dance} media="(prefers-reduced-motion: no-preference)" />}
            <img src={dancer} alt="" draggable="false" referrerPolicy="no-referrer" />
          </picture>
        )}
      </span>
      {playing && <span className="notes" aria-hidden="true"><Music2 /><Music2 /><Music2 /></span>}
    </div>
  );
}
