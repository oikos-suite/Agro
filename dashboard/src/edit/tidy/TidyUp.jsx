import { useCallback, useEffect, useState } from 'react';
import { ArrowLeft, Lock, RotateCcw } from 'lucide-react';
import { editStatus, lock } from '../editApi.js';
import AlbumEditor from '../AlbumEditor.jsx';
import UnlockCard from '../UnlockCard.jsx';
import { coverUrl } from '../../playlistApi.js';
import { tr } from '../../language/tr.js';
import TidyQueue from './TidyQueue.jsx';
import TidyReview from './TidyReview.jsx';
import { AllTidy, BeforeCheck, Checking, NotSetUp } from './TidyStates.jsx';
import { EMPTY } from './queue.js';
import { useCheck } from './useCheck.js';

/**
 * "Tidy up": unlock with the music server, check the library, go through what was found one by one,
 * then review and apply what was accepted. What was accepted or skipped stays while an album is open
 * in the editor.
 */
export default function TidyUp({ username, onBack, onUnauthorized }) {
  const [access, setAccess] = useState(null);
  const [stage, setStage] = useState({ name: 'queue' });
  const [queue, setQueue] = useState(EMPTY);
  const [error, setError] = useState('');

  const fail = useCallback((failure) => {
    if (failure.unauthorized) onUnauthorized?.();
    else if (failure.locked) setAccess((now) => ({ ...now, unlocked: false }));
    else setError(failure.message);
  }, [onUnauthorized]);
  const ask = useCallback(() => editStatus().then(setAccess).catch(fail), [fail]);
  useEffect(() => {
    void ask();
  }, [ask]);

  const { status, running, reload, start, cancel } = useCheck(!!access?.unlocked, fail);

  const check = () => {
    setError('');
    setQueue(EMPTY);
    void start();
  };
  /** Back from the editor or the review: the server's list has followed what was written. */
  const toQueue = (changed) => {
    setStage({ name: 'queue' });
    if (changed) void reload();
  };

  const ready = access?.unlocked && status;
  if (ready && stage.name === 'edit') {
    const { folder, coverKey } = stage.finding;
    return (
      <AlbumEditor folder={folder} coverSrc={coverKey ? coverUrl(coverKey) : null} doneLabel={tr('Back to tidying up')}
        back={<button type="button" className="pill-btn detail-back" onClick={() => toQueue(true)}><ArrowLeft size={14} /> {tr('Tidy up')}</button>}
        onClose={() => toQueue(true)} onApplied={() => toQueue(true)} />
    );
  }
  if (ready && stage.name === 'review') {
    return (
      <TidyReview queue={queue} serverUser={access.serverUser} onFail={fail}
        onBack={(ran) => {
          if (ran) setQueue((now) => ({ whole: [], taken: now.taken.filter((one) => one.id && !one.accepted) }));
          toQueue(ran);
        }} />
    );
  }

  const listed = ready && !running && status.last;
  return (
    <div className="tidy">
      <div className="tidy-top">
        <button type="button" className="pill-btn detail-back" onClick={onBack}><ArrowLeft size={14} /> {tr('Library')}</button>
        {listed && status.kinds.length > 0 && (
          <button type="button" className="pill-btn" onClick={check}><RotateCcw size={16} /> {tr('Check again')}</button>
        )}
        {ready && (
          <button type="button" className="pill-btn tidy-lock" title={tr('Editing unlocked as {0}', access.serverUser)}
            aria-label={tr('Lock {0}', access.server)} onClick={() => lock().then(ask).catch(fail)}>
            <Lock size={16} /> <span>{tr('Lock {0}', access.server)}</span>
          </button>
        )}
      </div>
      {error && <div className="ed-error" role="alert">{error}</div>}
      {ready && status.error && <div className="ed-error" role="alert">{tr('The check stopped: {0}', status.error)}</div>}
      {!access && !error && <div className="empty-hint">{tr('Loading…')}</div>}
      {access && !access.available && <NotSetUp username={username} server={access.server} />}
      {access?.available && !access.unlocked && <UnlockCard server={access.server} onUnlocked={ask} />}
      {ready && running && <Checking username={username} status={status} onCancel={cancel} />}
      {ready && !running && !status.last && <BeforeCheck username={username} onStart={check} />}
      {listed && status.kinds.length === 0 && <AllTidy username={username} last={status.last} onStart={check} />}
      {listed && status.kinds.length > 0 && (
        <TidyQueue username={username} status={status} queue={queue} setQueue={setQueue} onFail={fail}
          onReview={() => setStage({ name: 'review' })} onEdit={(finding) => setStage({ name: 'edit', finding })} />
      )}
    </div>
  );
}
