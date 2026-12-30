import { useEffect, useRef, useState } from 'react';
import { load } from './engine.js';

/** What scene.css says of the globe: its radius, how far down the canvas its top is, both in pixels, and the light. */
function sizes(canvas) {
  const style = getComputedStyle(canvas);
  const numbers = (text) => text.match(/[\d.]+/g).map(Number);
  const [radius, sky] = numbers(style.transformOrigin);
  return { radius, sky, hour: numbers(style.color).slice(0, 3).map((level) => (level / 255) ** 2.2) };
}

/**
 * The top of the person's planet, seen by whoever stands on it. It is drawn once and holds still, so
 * it costs nothing while the music plays, and once more when night falls. A plain round hill stands
 * in for it until then, and for good in a browser that cannot draw it.
 */
export default function Ground({ planet }) {
  const canvas = useRef(null);
  const [drawn, setDrawn] = useState(false);

  useEffect(() => {
    let globe;
    let gone = false;
    const draw = () => globe?.change({ planet });
    const themes = new MutationObserver(draw);
    const night = window.matchMedia?.('(prefers-color-scheme: dark)');
    themes.observe(document.documentElement, { attributeFilter: ['data-theme'] });
    night?.addEventListener('change', draw);
    load().then(({ table }) => {
      if (gone || !table) return;
      globe = table.add(canvas.current, { ground: sizes, playing: false, onDrawn: setDrawn });
      draw();
    }).catch((error) => console.error('The ground stays plain:', error));
    return () => {
      gone = true;
      themes.disconnect();
      night?.removeEventListener('change', draw);
      globe?.remove();
    };
  }, [planet]);

  return (
    <span className={`ground ${drawn ? 'is-drawn' : ''}`} aria-hidden="true">
      <canvas ref={canvas} />
    </span>
  );
}
