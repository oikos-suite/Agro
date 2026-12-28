import { Music2 } from 'lucide-react';

/**
 * An animal dancing on a planet, and the planet wearing the record that plays as its ring. Pictures
 * moved by CSS transforms only, so it costs next to nothing to leave open; still altogether when
 * the music pauses or the system asks for less motion (expressive/stage.css).
 */
export default function PlanetStage({ dancer, planet, artwork, playing, record }) {
  const cover = artwork ? { '--cover': `url("${artwork.replace(/"/g, '%22')}")` } : undefined;
  // The ring is there twice: whole behind the planet, and its near half again in front, so that no
  // seam shows where the two meet.
  const ring = (side) => (
    <span className={`record record-${side}`} aria-hidden="true">
      <span className="record-tilt">
        <span className="record-edge" style={cover} />
        <span className="record-disc" style={cover} />
        <span className="record-light" />
      </span>
    </span>
  );

  return (
    <div className={`planet-stage ${playing ? 'is-playing' : ''}`}>
      <img className="cloud cloud-far" src="/planets/cloud.webp" alt="" draggable="false" />
      {record && ring('far')}
      {planet && (
        <span className="planet">
          <img src={`/planets/${planet}.webp`} alt="" draggable="false" />
          <span className={`planet-light ${record ? 'has-ring' : ''}`} />
        </span>
      )}
      {record && ring('near')}
      <img className="cloud cloud-near" src="/planets/cloud.webp" alt="" draggable="false" />
      <span className="dancer">
        {dancer && <span className="hop"><img src={dancer} alt="" draggable="false" referrerPolicy="no-referrer" /></span>}
      </span>
      {playing && <span className="notes" aria-hidden="true"><Music2 /><Music2 /><Music2 /></span>}
    </div>
  );
}
