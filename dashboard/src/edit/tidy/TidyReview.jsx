import { useEffect, useState } from 'react';
import { ArrowLeft } from 'lucide-react';
import { many, tr } from '../../language/tr.js';
import ReviewApply from '../ReviewApply.jsx';
import { askFixes } from './tidyApi.js';
import { asked } from './queue.js';

/** The accepted fixes as the editor's own review: every tag that would change, then apply and undo. */
export default function TidyReview({ queue, serverUser, onBack, onFail }) {
  const [fixes, setFixes] = useState(null);

  useEffect(() => {
    let live = true;
    askFixes(asked(queue))
      .then(({ requests, changed }) => live && setFixes({
        changed, requests: requests.map((request) => ({ ...request, label: tr('Tidy up') }))
      }))
      .catch((failure) => {
        if (!live) return;
        onFail(failure);
        onBack(false);
      });
    return () => {
      live = false;
    };
    // Asked once, for what was accepted when the review opened.
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  if (!fixes) return <div className="empty-hint">{tr('Asking the server what would change…')}</div>;
  const { requests, changed } = fixes;
  const note = changed.length > 0 && (
    <div className="ed-error" role="note">
      {many(changed.length,
        '{0} file changed since the check and is left out. Check again to see how it is now.',
        '{0} files changed since the check and are left out. Check again to see how they are now.')}
      <ul className="tidy-changed">{changed.slice(0, 5).map((path) => <li key={path} className="tidy-path">{path}</li>)}</ul>
    </div>
  );
  if (requests.length === 0) {
    return (
      <div>
        <button type="button" className="pill-btn detail-back" onClick={() => onBack(false)}><ArrowLeft size={14} /> {tr('Tidy up')}</button>
        {note || <div className="empty-hint">{tr('Nothing is left to fix in what you accepted.')}</div>}
      </div>
    );
  }
  return (
    <ReviewApply title={tr('Tidy up')} requests={requests} serverUser={serverUser} note={note}
      doneLabel={tr('Back to tidying up')} undoneLabel={tr('Back to tidying up')} onBack={onBack} onApplied={() => onBack(true)} />
  );
}
