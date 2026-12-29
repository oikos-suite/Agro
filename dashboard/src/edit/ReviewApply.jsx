import { useEffect, useState } from 'react';
import { ArrowLeft, Check, FolderInput, ListChecks, Play, Tags, Undo2 } from 'lucide-react';
import Disc from '../expressive/Disc.jsx';
import { applyBatch, previewBatch, putCover } from './editApi.js';
import { folderAfter } from './draft.js';
import { STEPS, currentStep, failure, summary } from './progress.js';
import { useBatches } from './useBatches.js';
import { many, said, tr } from '../language/tr.js';

const FIELD_NAMES = {
  title: said('Title'), artist: said('Artist'), album: said('Album'), albumArtist: said('Album artist'),
  trackNo: said('Track'), discNo: said('Disc'), year: said('Year'), genre: said('Genre'),
};
const shown = (value) => (value === null || value === undefined || value === '' ? tr('none') : String(value));

function TagDiff({ change }) {
  const fields = Object.keys(FIELD_NAMES).filter((f) => shown(change.before[f]) !== shown(change.after[f]));
  return (
    <>
      <tr><td colSpan={4} className="ed-mono ed-diff-path">{change.path}</td></tr>
      {fields.map((f) => (
        <tr key={f}>
          <td className="ed-diff-field">{tr(FIELD_NAMES[f])}</td>
          <td><s>{shown(change.before[f])}</s></td>
          <td className="ed-diff-arrow">→</td>
          <td><b>{shown(change.after[f])}</b></td>
        </tr>
      ))}
    </>
  );
}

/**
 * What applying will do, then doing it: the server's own preview of every tag change and move,
 * and the five steps as the journal reports them, with the batch's undo once it is done.
 */
export default function ReviewApply({ title, folder, listing, request, cover, serverUser, onBack, onApplied }) {
  const [changes, setChanges] = useState(null);
  const [error, setError] = useState('');
  const batches = useBatches();
  const hasTags = request.files.length > 0;

  useEffect(() => {
    let live = true;
    if (!hasTags) {
      setChanges([]);
      return undefined;
    }
    previewBatch(request)
      .then((planned) => live && setChanges(planned.changes))
      .catch((failed) => live && setError(failed.message));
    return () => {
      live = false;
    };
  }, [request, hasTags]);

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
    const steps = [];
    if (retags.length || moves.length) steps.push(() => applyBatch(request));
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
        <div className="ed-review-grid">
          {cover && (
            <div className="ed-diff ed-diff-cover">
              <img src={cover.url} alt="" className="ed-review-cover" />
              <div><b>{tr('New cover')}</b><div className="card-subtitle">{tr('Written beside the tracks and into each file.')}</div></div>
            </div>
          )}
          {retags.length > 0 && (
            <div className="ed-diff">
              <div className="ed-row"><Disc size={40}><Tags size={18} /></Disc><b>{title}</b></div>
              <table className="ed-diff-table">
                <tbody>{retags.map((c) => <TagDiff key={c.path} change={c} />)}</tbody>
              </table>
            </div>
          )}
          {moves.length > 0 && (
            <div className="ed-diff">
              <div className="ed-row"><Disc size={40}><FolderInput size={18} /></Disc><b>{tr('Files that move')}</b></div>
              {moves.map((m) => (
                <div key={m.from} className="ed-mono ed-move"><s>{m.from}</s><br />{m.to}</div>
              ))}
            </div>
          )}
        </div>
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
                <Disc size={40}><b>{state === 'done' ? <Check size={16} /> : i + 1}</b></Disc>
                <b>{tr(label)}</b>
                <span>{tr(note)}</span>
              </li>
            );
          })}
        </ol>
        {stopped && <div className="ed-error" role="alert">{stopped}</div>}
        <div className="ed-row">
          {batches.phase === 'applied' ? (
            <button type="button" className="btn btn-primary" onClick={onApplied}><Check size={18} /> {tr('Back to the album')}</button>
          ) : (
            <button type="button" className="btn btn-primary" onClick={apply} disabled={batches.phase !== 'idle'}><Play size={18} /> {cta}</button>
          )}
          {(batches.phase === 'applied' || batches.phase === 'failed') && batches.runs.some(Boolean) && (
            <button type="button" className="btn btn-secondary" onClick={batches.undo}><Undo2 size={18} /> {tr('Undo this batch')}</button>
          )}
          {batches.phase === 'undone' && (
            <button type="button" className="btn btn-secondary" onClick={() => onBack(true)}><ArrowLeft size={18} /> {tr('Back to editing')}</button>
          )}
        </div>
      </div>
    </div>
  );
}
