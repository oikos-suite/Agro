import { useEffect, useRef, useState } from 'react';
import { load } from './engine.js';

/**
 * A planet that turns while the music plays, wearing the record as its ring. It rests as soon as the
 * music pauses, the tab is hidden or the stage is scrolled away. The picture stays until the globe is
 * drawn, and for good in a browser that cannot draw it.
 */
export default function Globe({ planet, artwork, playing, record }) {
  const canvas = useRef(null);
  const [globe, setGlobe] = useState(null);
  const [drawn, setDrawn] = useState(false);

  useEffect(() => {
    let own;
    let gone = false;
    load().then(({ sleeve, table }) => {
      if (gone || !table) return;
      own = table.add(canvas.current, { reach: 1.95, playing: false, onDrawn: setDrawn });
      setGlobe({ change: own.change, sleeve });
    }).catch((error) => console.error('The planet stays a picture:', error));
    return () => { gone = true; own?.remove(); };
  }, []);

  useEffect(() => { globe?.change({ planet, playing }); }, [globe, planet, playing]);

  useEffect(() => {
    if (!globe) return undefined;
    let gone = false;
    if (record) globe.sleeve(artwork ?? '').then((image) => { if (!gone) globe.change({ image }); });
    else globe.change({ image: null });
    return () => { gone = true; };
  }, [globe, artwork, record]);

  return (
    <span className={`globe ${drawn ? 'is-drawn' : ''}`} aria-hidden="true">
      <img src={`/planets/${planet}.webp`} alt="" draggable="false" />
      <canvas ref={canvas} />
    </span>
  );
}
