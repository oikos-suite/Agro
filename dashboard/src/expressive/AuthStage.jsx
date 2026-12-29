import { Globe } from 'lucide-react';
import LanguageButton from '../components/LanguageButton.jsx';
import PlanetStage from '../stage/PlanetStage.jsx';
import { tr } from '../language/tr.js';

/** GitHub's mark. lucide no longer ships brand logos, so it is drawn here. */
function GitHubMark() {
  return (
    <svg viewBox="0 0 16 16" width="15" height="15" fill="currentColor" aria-hidden="true">
      <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z" />
    </svg>
  );
}

/**
 * The signed-out page around the sign-in or setup card: Agro's own little horse
 * dancing on its planet, what this server is in a line, and the card itself beside them.
 */
export default function AuthStage({ children }) {
  return (
    <div className="auth-stage">
      <div className="auth-language"><LanguageButton /></div>
      <section className="auth-hero">
        <PlanetStage dancer="/friends/dance-horse.webp" dance="/friends/dance-horse.avif" planet="lavender" playing record />
        <h1 className="auth-hero-title">{tr('Your music, on every device you own.')}</h1>
        <p className="auth-hero-sub">
          {tr('Start on your desktop, pick up on your phone, listen along with friends, on a server you run, with every social switch off until you turn it on.')}
        </p>
      </section>

      <section className="auth-side">
        {children}
      </section>

      <footer className="auth-stage-footer">
        <a className="auth-footer-link" href="https://github.com/oikos-suite/Agro" target="_blank" rel="noreferrer">
          <GitHubMark />
          GitHub
        </a>
        <a className="auth-footer-link" href="https://oikos-suite.github.io/Agro" target="_blank" rel="noreferrer">
          <Globe size={15} />
          {tr('Website')}
        </a>
      </footer>
    </div>
  );
}
