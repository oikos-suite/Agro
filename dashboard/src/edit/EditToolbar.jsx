import { ListChecks, Undo2, X } from 'lucide-react';

/** The floating bar: how many changes are waiting, take back the last, drop them all, review. */
export default function EditToolbar({ count, onUndo, onDiscard, onReview, canUndo }) {
  return (
    <div className="ed-bar">
      <b>{count === 0 ? 'No changes yet' : `${count} ${count === 1 ? 'change' : 'changes'}`}</b>
      <button type="button" className="icon-btn" aria-label="Undo the last change" onClick={onUndo} disabled={!canUndo}>
        <Undo2 size={18} />
      </button>
      <button type="button" className="icon-btn" aria-label="Leave edit mode without saving" onClick={onDiscard}>
        <X size={18} />
      </button>
      <button type="button" className="btn btn-primary" onClick={onReview} disabled={count === 0}>
        <ListChecks size={18} /> Review
      </button>
    </div>
  );
}
