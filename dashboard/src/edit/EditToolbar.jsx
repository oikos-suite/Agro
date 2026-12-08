import { ListChecks, Undo2, X } from 'lucide-react';

/** The floating toolbar: how many changes are waiting, take back the last, drop them all, review. */
export default function EditToolbar({ count, onUndo, onDiscard, onReview, canUndo }) {
  return (
    <div className="ftb">
      <div className="ftb-bar">
        <b>{count === 0 ? 'No changes yet' : `${count} ${count === 1 ? 'change' : 'changes'}`}</b>
        <button type="button" className="ftb-ic" aria-label="Undo the last change" onClick={onUndo} disabled={!canUndo}>
          <Undo2 size={20} />
        </button>
        <button type="button" className="ftb-ic" aria-label="Leave edit mode without saving" onClick={onDiscard}>
          <X size={20} />
        </button>
      </div>
      <button type="button" className="efab" onClick={onReview} disabled={count === 0}>
        <ListChecks size={22} /> Review
      </button>
    </div>
  );
}
