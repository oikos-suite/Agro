import Avatar from '../../Avatar.jsx';
import PersonName from '../../friends/PersonName.jsx';
import { formatWhen } from './query.js';
import { many, tr } from '../../language/tr.js';

/**
 * How each kind of event is said after the person's name. The server's `summary` says it too, but in
 * English and with their username.
 */
const SAYS = {
  MILESTONE: ({ count, artist }) => many(count, 'reached {0} play of {1}', 'reached {0} plays of {1}', artist),
  ON_REPEAT: ({ count, title, artist }) => many(count, 'played {1} by {2} {0} time today', 'played {1} by {2} {0} times today', title, artist),
  NEW_FAVOURITE: ({ count, artist }) => many(count, 'is getting into {1}: {0} song so far', 'is getting into {1}: {0} songs so far', artist)
};
/** A server newer than this page may know of others. */
const other = ({ summary, title }) => summary || tr('listened to {0}', title);

/** Milestones, repeat plays and new favourites from friends who share them, newest first. */
export default function ActivityFeed({ items, loaded }) {
  if (items.length === 0) {
    return (
      <div className="empty-hint">
        {loaded ? tr('Quiet for now. Friends\' milestones, repeats and new favourites show up here.') : tr('Loading…')}
      </div>
    );
  }

  return (
    <div className="card">
      <ol className="feed-timeline">
        {items.map((item, index) => (
          <li key={`${item.username}-${item.at}-${index}`} className="feed-event">
            <Avatar username={item.username} size={44} />
            <span className="feed-text">
              <span><b><PersonName username={item.username} at /></b> {(SAYS[item.kind] ?? other)(item)}</span>
              <span className="feed-when">{formatWhen(item.at)}</span>
            </span>
          </li>
        ))}
      </ol>
    </div>
  );
}
