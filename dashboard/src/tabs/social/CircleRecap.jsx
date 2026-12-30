import Avatar from '../../Avatar.jsx';
import { usePerson } from '../../friends/people.js';
import PersonName from '../../friends/PersonName.jsx';
import { anthemOf } from './query.js';
import { many, tr } from '../../language/tr.js';

/** The circle's period at a glance: the song it was about, who is in it, and who heard the hits first. */
export default function CircleRecap({ recap }) {
  return (
    <div className="circle-top">
      <div className="card circle-anthem">
        <span className="stats-overline">{anthemOf(recap.period)}</span>
        <div className="stats-top-song">
          <div className="stats-top-song-text">
            <span className="stats-top-title">{recap.anthem.title}</span>
            <span className="stats-top-artist">{recap.anthem.artist}</span>
          </div>
          <span className="stats-top-count">×{recap.anthem.plays}</span>
        </div>
        <div className="circle-members">
          {recap.members.map(member => (
            <Member key={member} username={member} />
          ))}
          <span className="circle-count">{many(recap.members.length, '{0} in the circle', '{0} in the circle')}</span>
        </div>
      </div>

      {recap.trendsetter && (
        <div className="card circle-trend">
          <Avatar username={recap.trendsetter.username} size={76} listening />
          <span className="stats-top-song-text">
            <span className="stats-overline">{tr('Trendsetter')}</span>
            <span className="stats-top-title"><PersonName username={recap.trendsetter.username} at /></span>
            <span className="stats-top-artist">{many(recap.trendsetter.firsts, 'First on {0} of the top songs', 'First on {0} of the top songs')}</span>
          </span>
        </div>
      )}
    </div>
  );
}

function Member({ username }) {
  const { name } = usePerson(username);
  return (
    <span className="circle-member" title={name}>
      <Avatar username={username} size={34} />
    </span>
  );
}
