import { useState } from 'react';
import { tr } from '../../language/tr.js';
import { ago } from '../../tabs/vault/sections.js';
import TidyCard from './TidyCard.jsx';
import TidyDone from './TidyDone.jsx';
import TidyHero, { ReviewButton } from './TidyHero.jsx';
import TidyKinds from './TidyKinds.jsx';
import { accepted, acceptKind, decide, left, nextKind, revisit, takeBack } from './queue.js';
import { useFindings } from './useFindings.js';

/** The problems as one queue: the kinds beside the card on top, and the review above them. */
export default function TidyQueue({ username, status, queue, setQueue, onReview, onEdit, onFail }) {
  const { kinds, last } = status;
  const [picked, setPicked] = useState(null);
  const kind = nextKind(queue, kinds, picked);
  const total = kinds.find((one) => one.kind === kind);
  // A new list has a new time, a new count, or both.
  const check = `${last.finishedAt} ${JSON.stringify(kinds)}`;
  const finding = useFindings(total, check, queue, onFail);

  const waiting = kinds.reduce((sum, one) => sum + left(queue, one).all, 0);
  const yes = accepted(queue, kinds);
  const act = (change) => {
    // The kind on screen stays the one to go on with, wherever the queue began.
    setPicked(kind);
    setQueue(change);
  };

  return (
    <>
      <TidyHero username={username} count={waiting} kind={tr('Tidy up · checked {0}', ago(last.finishedAt * 1000))}
        title={tr('Things to tidy')} dancing={!kind}
        action={last.writable && <ReviewButton accepted={yes} main={!kind} onClick={onReview} />}>
        <p>{last.writable
          ? tr('Nothing is written yet. What you accept waits in the review.')
          : tr('Agro can read the music folder but not write to it, so it can show these and not fix them. Give the user Agro runs as the right to write there, then check again.')}</p>
      </TidyHero>
      <div className="tidy-body">
        <TidyKinds kinds={kinds} queue={queue} active={kind} onPick={setPicked} />
        {finding && (
          <TidyCard finding={finding} total={total} queue={queue} writable={last.writable}
            onAccept={() => act((now) => decide(now, finding, true))}
            onAcceptAll={() => act((now) => acceptKind(now, kind))}
            onSkip={() => act((now) => decide(now, finding, false))}
            onTakeBack={() => act(takeBack)}
            onEdit={() => onEdit(finding)} />
        )}
        {kind && !finding && <div className="empty-hint tidy-deck">{tr('Loading…')}</div>}
        {!kind && (
          <TidyDone accepted={yes} skipped={queue.taken.some((one) => one.id && !one.accepted)} onRevisit={() => setQueue(revisit)} />
        )}
      </div>
    </>
  );
}
