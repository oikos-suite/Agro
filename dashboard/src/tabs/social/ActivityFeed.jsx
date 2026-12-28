import { Activity, Award, Heart, Repeat } from 'lucide-react';
import Avatar from '../../Avatar.jsx';
import PersonName from '../../friends/PersonName.jsx';
import Disc from '../../expressive/Disc.jsx';
import { formatWhen } from './query.js';

/** What each kind of event is drawn as: its icon on a disc of its own colour. */
const KINDS = {
  MILESTONE: { icon: Award, tone: 'amber' },
  ON_REPEAT: { icon: Repeat, tone: 'leaf' },
  NEW_FAVOURITE: { icon: Heart, tone: 'pink' }
};

/** Milestones, repeat plays and new favourites from friends who share them, newest first. */
export default function ActivityFeed({ items, loaded }) {
  if (items.length === 0) {
    return (
      <div className="empty-hint">
        {loaded ? 'Quiet for now. Friends\' milestones, repeats and new favourites show up here.' : 'Loading…'}
      </div>
    );
  }

  return (
    <div className="card">
      <ol className="feed-timeline">
        {items.map((item, index) => {
          const kind = KINDS[item.kind] ?? { icon: Activity, tone: 'amber' };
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
                <span><b><PersonName username={item.username} at /></b> {item.summary || `listened to ${item.title}`}</span>
                <span className="feed-when">{item.artist ? `${item.artist} · ` : ''}{formatWhen(item.at)}</span>
              </span>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
