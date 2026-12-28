/**
 * An animal dancing on a planet, and the planet wearing the record that plays as its ring. Still
 * pictures moved by CSS transforms only, so it costs nothing to leave open; still altogether when
 * the music pauses or the system asks for less motion (expressive/stage.css).
 */
export default function PlanetStage({ animal, planet, artwork, playing, record }) {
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
      <img className="planet" src={`/planets/${planet}.webp`} alt="" draggable="false" />
      {record && half('near')}
      <span className="dancer">
        <img src={`/friends/dance-${animal}.webp`} alt="" draggable="false" />
      </span>
      {playing && (
        <span className="notes" aria-hidden="true">
          <i>♪</i><i>♫</i><i>♪</i>
        </span>
      )}
    </div>
  );
}
