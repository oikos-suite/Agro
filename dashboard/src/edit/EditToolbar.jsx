import { ListChecks, Undo2, X } from 'lucide-react';
import { many, tr } from '../language/tr.js';

/** The floating bar: how many changes are waiting, take back the last, drop them all, review. */
export default function EditToolbar({ count, onUndo, onDiscard, onReview, canUndo }) {
  return (
    <div className="ed-bar">
      <b>{count === 0 ? tr('No changes yet') : many(count, '{0} change', '{0} changes')}</b>
      <button type="button" className="icon-btn" aria-label={tr('Undo the last change')} onClick={onUndo} disabled={!canUndo}>
        <Undo2 size={18} />
      </button>
      <button type="button" className="icon-btn" aria-label={tr('Leave edit mode without saving')} onClick={onDiscard}>
        <X size={18} />
      </button>
      <button type="button" className="btn btn-primary" onClick={onReview} disabled={count === 0}>
        <ListChecks size={18} /> {tr('Review')}
      </button>
    </div>
  );
}
