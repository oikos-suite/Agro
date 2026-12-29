import { useState } from 'react';
import { THEMES, currentTheme, wearTheme } from '../theme.js';
import { said, tr } from '../language/tr.js';

const LABELS = { cream: said('Cream'), colour: said('Planet colour'), night: said('Night') };

const DRAWINGS = {
  cream: (
    <>
      <circle cx="12" cy="12" r="4.4" />
      <path d="M12 2.6v2.2M12 19.2v2.2M2.6 12h2.2M19.2 12h2.2M5.4 5.4l1.5 1.5M17.1 17.1l1.5 1.5M5.4 18.6l1.5-1.5M17.1 6.9l1.5-1.5" />
    </>
  ),
  colour: (
    <>
      <circle cx="12" cy="12" r="5.6" />
      <path d="M7.4 15.2c-3.5 2.2-5.4 3.9-4.8 4.7 1 1.3 6.9-1.7 12.4-6.2s8.5-8.9 7.5-10.1c-.6-.8-2.8-.1-5.7 1.5" />
    </>
  ),
  night: <path d="M20 14.3A8.3 8.3 0 0 1 9.7 4a8.3 8.3 0 1 0 10.3 10.3z" />
};

/** One button through the three themes. It shows the one being worn. */
export default function ThemeButton() {
  const [theme, setTheme] = useState(currentTheme);
  const next = THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length];

  function turn() {
    wearTheme(next);
    setTheme(next);
  }

  return (
    <button
      type="button"
      className="theme-button"
      onClick={turn}
      aria-label={tr('Theme: {0}. Switch to {1}.', tr(LABELS[theme]), tr(LABELS[next]))}
      title={tr(LABELS[theme])}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true" key={theme}>{DRAWINGS[theme]}</svg>
    </button>
  );
}
