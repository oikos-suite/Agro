import { useEffect, useRef } from 'react';
import { Check } from 'lucide-react';
import { number, tr } from '../../language/tr.js';
import { left } from './queue.js';
import { KINDS } from './words.js';

/** The kinds of problem with how many are left of each. Pressing one goes to it. */
export default function TidyKinds({ kinds, queue, active, onPick }) {
  const list = useRef(null);
  // On a phone the kinds go sideways, and the queue moves on by itself: keep its kind in sight.
  useEffect(() => {
    const on = list.current.querySelector('.on');
    if (on) list.current.scrollLeft = on.offsetLeft - (list.current.clientWidth - on.clientWidth) / 2;
  }, [active]);
  return (
    <ul ref={list} className="tidy-kinds" aria-label={tr('Kinds of problem')}>
      {kinds.map((total) => {
        const { kind } = total;
        const waiting = left(queue, total).all;
        return (
          <li key={kind}>
            <button type="button" className={`tidy-kind ${kind === active ? 'on' : ''}`} aria-current={kind === active || undefined}
              disabled={waiting === 0} onClick={() => onPick(kind)}>
              <b className="tidy-kind-count">
                {waiting === 0 ? <Check size={18} aria-label={tr('None left')} /> : <span key={waiting}>{number(waiting)}</span>}
              </b>
              <span>{tr(KINDS[kind].label)}</span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
