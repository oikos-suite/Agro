import { ListChecks } from 'lucide-react';
import { danceOf } from '../../friends/look.js';
import { usePerson } from '../../friends/people.js';
import Dancer from '../../stage/Dancer.jsx';
import { number, tr } from '../../language/tr.js';

/**
 * The top of the page: the person's own animal on their planet's colour, how many things are left,
 * and the way to the review. It dances while a check runs and once everything is tidy.
 */
export default function TidyHero({ username, count, kind, title, children, dancing = false, asleep = false, action }) {
  const { look } = usePerson(username);
  return (
    <section className="tidy-hero">
      <Dancer look={look} dance={look && danceOf(look)} playing={dancing} awake={!asleep} />
      {count !== undefined && <b className="tidy-count" key={count}>{number(count)}</b>}
      <div className="tidy-hero-words">
        <div className="detail-kind">{kind}</div>
        <h2 className="tidy-hero-title">{title}</h2>
        {children}
      </div>
      {action}
    </section>
  );
}

/** The button of the hero: what was accepted, waiting to be looked at. Amber once nothing else is. */
export function ReviewButton({ accepted, main, onClick }) {
  return (
    <button type="button" className={`btn ${main && accepted ? 'btn-primary' : 'btn-secondary'} tidy-review`} onClick={onClick} disabled={!accepted}>
      <ListChecks size={20} /> {tr('Review {0}', number(accepted))}
    </button>
  );
}
