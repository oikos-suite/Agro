/**
 * An animal dancing on a planet, and the planet wearing the record that plays as its ring. Still
 * pictures moved by CSS transforms only, so it costs nothing to leave open; still altogether when
 * the music pauses or the system asks for less motion (expressive/stage.css). The place is kept
 * empty until it is known whose animal and planet they are.
 */
export default function PlanetStage({ dancer, planet, artwork, playing, record }) {
  // The ring is drawn twice, its far half behind the planet and its near half in front.
  const half = (side) => (
    <span className={`record record-${side}`} aria-hidden="true">
      <span className="record-tilt">
        <span className="record-disc" style={artwork ? { '--cover': `url("${artwork.replace(/"/g, '%22')}")` } : undefined} />
      </span>
    </span>
  );

  return (
    <div className={`planet-stage ${playing ? 'is-playing' : ''}`}>
      {record && half('far')}
      {planet && <img className="planet" src={`/planets/${planet}.webp`} alt="" draggable="false" />}
      {record && half('near')}
      <span className="dancer">
        {dancer && <img src={dancer} alt="" draggable="false" referrerPolicy="no-referrer" />}
      </span>
      {playing && (
        <span className="notes" aria-hidden="true">
          <i>♪</i><i>♫</i><i>♪</i>
        </span>
      )}
    </div>
  );
}
