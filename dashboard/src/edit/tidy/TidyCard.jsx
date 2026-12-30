import { useLayoutEffect, useRef } from 'react';
import { Check, CheckCheck, FolderOpen, PencilLine, SkipForward, Undo2 } from 'lucide-react';
import { many, tr } from '../../language/tr.js';
import { left } from './queue.js';
import TidyPanes from './TidyPanes.jsx';
import { KINDS, nameOf, titleOf } from './words.js';

const FORWARD = [
  { transform: 'translateY(-16px) scale(0.955)', opacity: 0.35 },
  { transform: 'none', opacity: 1 }
];

/** Whether what comes up may move: not for who asked for calm. */
const moves = () => !!window.matchMedia?.('(prefers-reduced-motion: no-preference)').matches;

/**
 * The button that was pressed can go away with its problem. Whoever goes through from the keyboard
 * then goes on from the same one, or from Skip when this problem has no fix to accept.
 */
function refocus(card, last) {
  if (!last || document.activeElement !== document.body) return;
  const accept = (last.whole || last.accepted) && card.querySelector('.tidy-accept');
  (accept || card.querySelector('.tidy-skip')).focus({ preventScroll: true });
}

/**
 * One problem on top of the pile: what it is, how it looks now and after, and what to do about it.
 * The next one comes forward from the pile.
 */
export default function TidyCard({ finding, total, queue, writable, onAccept, onAcceptAll, onSkip, onEdit, onTakeBack }) {
  const card = useRef(null);
  useLayoutEffect(() => {
    // On a phone the buttons are far down: the next one is read from its top.
    if (card.current.getBoundingClientRect().top < 0) card.current.scrollIntoView({ block: 'start' });
    refocus(card.current, queue.taken.at(-1));
    if (moves()) card.current.animate(FORWARD, { duration: 420, easing: 'cubic-bezier(0.22, 1.35, 0.36, 1)' });
  }, [finding.id]); // eslint-disable-line react-hooks/exhaustive-deps

  const { kind, folder, fix } = finding;
  const { label, why, icon: Icon } = KINDS[kind];
  const waiting = left(queue, total);
  const behind = Math.min(2, waiting.all - 1);
  const canFix = writable && !!fix;
  const canOpen = writable && kind !== 'unreadable';
  return (
    <div className="tidy-deck" data-behind={behind}>
      <article ref={card} className="card tidy-card">
        <div className="tidy-card-top">
          <span className="tidy-chip"><Icon size={16} /> {tr(label)}</span>
          <span className="card-subtitle">{tr(why)}</span>
        </div>
        <div>
          <h3 className="tidy-title" aria-live="polite">{titleOf(finding)}</h3>
          {folder && kind !== 'duplicate' && nameOf(finding) !== folder && <div className="tidy-path">{folder}</div>}
        </div>
        <TidyPanes finding={finding} />
        {writable && !fix && canOpen && kind !== 'duplicate' && (
          <p className="card-subtitle">{tr('Your files do not say what is right, so this one is yours to fill in.')}</p>
        )}
        <div className="tidy-actions">
          {canFix && <button type="button" className="btn btn-primary tidy-accept" onClick={onAccept}><Check size={20} /> {tr('Accept')}</button>}
          {canOpen && (
            <button type="button" className={`btn ${canFix || kind === 'duplicate' ? 'btn-secondary' : 'btn-primary'}`} onClick={onEdit}>
              {canFix ? <PencilLine size={18} /> : <FolderOpen size={18} />} {canFix ? tr('Edit') : tr('Open the album')}
            </button>
          )}
          <button type="button" className="btn btn-secondary tidy-skip" onClick={onSkip}><SkipForward size={18} /> {tr('Skip')}</button>
          {queue.taken.length > 0 && (
            <button type="button" className="icon-btn" aria-label={tr('Take back the last choice')} title={tr('Take back the last choice')} onClick={onTakeBack}>
              <Undo2 size={18} />
            </button>
          )}
          {canFix && waiting.fixes > 1 && (
            <button type="button" className="btn btn-secondary tidy-all" onClick={onAcceptAll}>
              <CheckCheck size={18} /> {many(waiting.fixes, 'All {0} like this', 'All {0} like this')}
            </button>
          )}
        </div>
      </article>
    </div>
  );
}
