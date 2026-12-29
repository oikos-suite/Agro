import { useRef, useState } from 'react';
import { Globe } from 'lucide-react';
import { tell } from '../dialogs.js';
import { choose, useLanguage } from '../language/language.js';
import { LANGUAGES, tr } from '../language/tr.js';

/**
 * The language everything is said in: a round button, and the short list it opens under itself.
 * `everywhere` is for whoever has a kolbxyz account, whose choice holds in every service.
 */
export default function LanguageButton({ everywhere = false }) {
  const spoken = useLanguage();
  const button = useRef(null);
  const [place, setPlace] = useState({});

  function underTheButton() {
    const { bottom, right } = button.current.getBoundingClientRect();
    setPlace({ top: bottom + 8, right: document.documentElement.clientWidth - right });
  }

  const pick = (next) => choose(next).catch((failure) => tell(tr('That did not work'), { text: tr(failure.message) }));

  return (
    <>
      <button
        ref={button}
        type="button"
        className="theme-button"
        popoverTarget="languages"
        onClick={underTheButton}
        aria-label={tr('Language: {0}', LANGUAGES[spoken])}
        title={tr('Language')}
      >
        <Globe aria-hidden="true" />
      </button>
      <div id="languages" className="languages" popover="auto" style={place}>
        {Object.entries(LANGUAGES).map(([it, name]) => (
          <button
            key={it}
            type="button"
            lang={it}
            aria-pressed={it === spoken}
            popoverTarget="languages"
            popoverTargetAction="hide"
            onClick={() => pick(it)}
          >
            {name}
          </button>
        ))}
        {everywhere && <p>{tr('The same in every kolbxyz service.')}</p>}
      </div>
    </>
  );
}
