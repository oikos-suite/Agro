import { useEffect, useRef } from 'react';
import { PartyPopper, RotateCcw } from 'lucide-react';
import { tr } from '../../language/tr.js';

/** The end of the queue: every problem was accepted or skipped. */
export default function TidyDone({ accepted, skipped, onRevisit }) {
  const card = useRef(null);
  // The last button pressed went away with its problem: say where that leads.
  useEffect(() => {
    if (document.activeElement === document.body) card.current.focus({ preventScroll: true });
  }, []);
  return (
    <div ref={card} tabIndex={-1} className="card ed-pop tidy-done">
      <PartyPopper size={34} className="quiet-icon" />
      <div>
        <h3 className="tidy-title">{tr('All caught up')}</h3>
        <p className="card-subtitle">{accepted ? tr('Review what you accepted, then apply it.') : tr('You skipped everything, so there is nothing to apply.')}</p>
      </div>
      {skipped && (
        <button type="button" className="btn btn-secondary" onClick={onRevisit}>
          <RotateCcw size={18} /> {tr('Go through the skipped ones')}
        </button>
      )}
    </div>
  );
}
