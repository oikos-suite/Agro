/**
 * The dashboard's three themes, as on kolbxyz play!: cream, the colour of the person's own planet,
 * and night. The choice stays in this browser. Until there is one the system decides, through
 * `color-scheme: light dark` in styles/tokens.css.
 */
export const THEMES = ['cream', 'colour', 'night'];
const KEY = 'agro.theme';

function kept() {
  // Storage can be blocked (private windows, strict settings): the system's choice then stands.
  try {
    const theme = localStorage.getItem(KEY);
    return THEMES.includes(theme) ? theme : null;
  } catch {
    return null;
  }
}

/** The theme on screen, whoever chose it. */
export function currentTheme() {
  const chosen = document.documentElement.dataset.theme;
  if (THEMES.includes(chosen)) return chosen;
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ? 'night' : 'cream';
}

export function wearTheme(theme) {
  document.documentElement.dataset.theme = theme;
  try {
    localStorage.setItem(KEY, theme);
  } catch {
    // Not kept: the theme lasts as long as the page does.
  }
}

/** Called once before the first render, so a remembered theme never flashes another first. */
export function wearKeptTheme() {
  const theme = kept();
  if (theme) document.documentElement.dataset.theme = theme;
}
