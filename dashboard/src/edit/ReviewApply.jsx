import { useEffect, useState } from 'react';
import { ArrowLeft, Check, ListChecks, Play, Undo2 } from 'lucide-react';
import { applyBatch, previewBatch, putCover } from './editApi.js';
import { folderAfter } from './draft.js';
import { STEPS, currentStep, failure, summary } from './progress.js';
import ReviewChanges from './ReviewChanges.jsx';
import { useBatches } from './useBatches.js';
import { many, tr } from '../language/tr.js';

/** What every request would change, asked one after the other: each makes the server read its files. */
async function previewAll(requests) {
  const changes = [];
  for (const request of requests) changes.push(...(await previewBatch(request)).changes);
  return changes;
}

/**
 * What applying will do, then doing it: the server's own preview of every tag change and move,
 * and the five steps as the journal reports them, with the batch's undo once it is done.
 *
 * `requests` run one after the other. `heading` names what they all belong to; without one, each
 * folder's changes are named after it. `note` is something to know before applying.
 */
export default function ReviewApply({
  title, heading, folder, listing, requests, cover, serverUser, note, doneLabel,
  undoneLabel = tr('Back to editing'), onBack, onApplied
}) {
  const [changes, setChanges] = useState(null);
  const [error, setError] = useState('');
  const batches = useBatches();

  useEffect(() => {
    let live = true;
    previewAll(requests)
      .then((planned) => live && setChanges(planned))
      .catch((failed) => live && setError(failed.message));
    return () => {
      live = false;
    };
  }, [requests]);

  if (error) {
    return (
      <div>
        <button type="button" className="pill-btn detail-back" onClick={() => onBack(false)}><ArrowLeft size={14} /> {title}</button>
        <div className="ed-error" role="alert">{error}</div>
      </div>
    );
  }
  if (!changes) return <div className="empty-hint">{tr('Asking the server what would change…')}</div>;

  const retags = changes.filter((c) => c.kind === 'tags');
  const moves = changes.filter((c) => c.kind === 'move');
  const step = batches.phase === 'idle' ? -1 : currentStep(batches.runs);
  const total = retags.length + moves.length + (cover ? 1 : 0);

  function apply() {
    const steps = retags.length || moves.length ? requests.map((request) => () => applyBatch(request)) : [];
    if (cover) {
      const target = folderAfter(folder, changes, listing.tracks.map((t) => t.path));
      steps.push(() => putCover(target, cover.file));
    }
    batches.start(steps);
  }

  const busy = batches.phase === 'applying' || batches.phase === 'undoing';
  const stopped = failure(batches.runs) || batches.error;
  const cta = { idle: many(total, 'Apply {0} change', 'Apply {0} changes'), applying: tr('Applying…'), applied: tr('Applied'), undoing: tr('Undoing…'), undone: tr('Undone'), failed: tr('Stopped') }[batches.phase];

  return (
    <div>
      <button type="button" className="pill-btn detail-back" onClick={() => onBack(batches.phase !== 'idle')} disabled={busy}>
        <ArrowLeft size={14} /> {title}
      </button>
      <div className="card ed-pop">
        <div className="card-header">
          <div>
            <div className="card-title"><ListChecks size={18} /> {many(total, '{0} change', '{0} changes')}</div>
            <div className="card-subtitle">{tr('{0} · signed as {1}', summary(changes, cover), serverUser)}</div>
          </div>
        </div>
        {note}
        <ReviewChanges heading={heading} cover={cover} retags={retags} moves={moves} />
      </div>
      <div className="card">
        <div className="card-header">
          <div>
            <div className="card-title"><Play size={18} /> {tr('Apply')}</div>
            <div className="card-subtitle">{tr('The same path as an upload: Agro writes in the library folder, then runs the archive hook so the server rescans.')}</div>
          </div>
        </div>
        <div className="ed-progress" role="progressbar" aria-valuemin={0} aria-valuemax={STEPS.length}
          aria-valuenow={Math.max(0, step)}>
          <div className={busy ? 'ed-progress-fill moving' : 'ed-progress-fill'}
            style={{ width: `${Math.max(4, Math.min(100, ((step + 0.5) / STEPS.length) * 100))}%` }} />
        </div>
        <ol className="ed-steps">
          {STEPS.map(([label, note], i) => {
            const state = i < step ? 'done' : i === step ? 'now' : '';
            return (
              <li key={i} className={state}>
                <b className="ed-step-n">{state === 'done' ? <Check size={16} /> : i + 1}</b>
                <b>{tr(label)}</b>
                <span>{tr(note)}</span>
              </li>
            );
          })}
        </ol>
        {stopped && <div className="ed-error" role="alert">{stopped}</div>}
        <div className="ed-row">
          {batches.phase === 'applied' ? (
            <button type="button" className="btn btn-primary" onClick={onApplied}><Check size={18} /> {doneLabel}</button>
          ) : (
            <button type="button" className="btn btn-primary" onClick={apply} disabled={batches.phase !== 'idle'}><Play size={18} /> {cta}</button>
          )}
          {(batches.phase === 'applied' || batches.phase === 'failed') && batches.runs.some(Boolean) && (
            <button type="button" className="btn btn-secondary" onClick={batches.undo}><Undo2 size={18} /> {tr('Undo this batch')}</button>
          )}
          {batches.phase === 'undone' && (
            <button type="button" className="btn btn-secondary" onClick={() => onBack(true)}><ArrowLeft size={18} /> {undoneLabel}</button>
          )}
        </div>
      </div>
    </div>
  );
}
