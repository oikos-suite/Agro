import { Activity, Award, Heart, Repeat } from 'lucide-react';
import Avatar from '../../Avatar.jsx';
import PersonName from '../../friends/PersonName.jsx';
import Disc from '../../expressive/Disc.jsx';
import { formatWhen } from './query.js';
import { many, tr } from '../../language/tr.js';

/**
 * What each kind of event is drawn as, its icon on a disc of its own colour, and how it is said after
 * the person's name. The server's `summary` says it too, but in English and with their username.
 */
const KINDS = {
  MILESTONE: {
    icon: Award, tone: 'amber',
    says: ({ count, artist }) => many(count, 'reached {0} play of {1}', 'reached {0} plays of {1}', artist)
  },
  ON_REPEAT: {
    icon: Repeat, tone: 'leaf',
    says: ({ count, title, artist }) => many(count, 'played {1} by {2} {0} time today', 'played {1} by {2} {0} times today', title, artist)
  },
  NEW_FAVOURITE: {
    icon: Heart, tone: 'pink',
    says: ({ count, artist }) => many(count, 'is getting into {1}: {0} song so far', 'is getting into {1}: {0} songs so far', artist)
  }
};
/** A server newer than this page may know of others. */
const OTHER = { icon: Activity, tone: 'amber', says: ({ summary, title }) => summary || tr('listened to {0}', title) };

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
        {items.map((item, index) => {
          const kind = KINDS[item.kind] ?? OTHER;
          const Icon = kind.icon;
          return (
            <li key={`${item.username}-${item.at}-${index}`} className="feed-event">
              <span className="feed-avatar">
                <Avatar username={item.username} size={44} />
                <Disc size={26} className={`feed-badge disc-${kind.tone}`}>
                  <Icon size={13} strokeWidth={3} />
                </Disc>
              </span>
              <span className="feed-text">
                <span><b><PersonName username={item.username} at /></b> {kind.says(item)}</span>
                <span className="feed-when">{formatWhen(item.at)}</span>
              </span>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
