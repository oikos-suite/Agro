import { Mic2, Music2, Users } from 'lucide-react';
import Avatar from '../../Avatar.jsx';
import { usePerson } from '../../friends/people.js';
import PersonName from '../../friends/PersonName.jsx';
import Disc from '../../expressive/Disc.jsx';
import { anthemOf } from './query.js';
import { splitTitle } from '../stats/format.js';
import { many, tr } from '../../language/tr.js';

/**
 * The circle's period in one page: who is in it, the song it was about, who heard the hits first,
 * what it played, and how alike each pair of friends' taste is.
 */
export default function CircleRecap({ recap, loaded }) {
  // A recap with nothing in it is one line, not three empty cards.
  const empty = !recap || (!recap.anthem && !recap.topTracks.length && !recap.topArtists.length && !recap.matrix.length);
  if (empty) {
    return <div className="empty-hint">{loaded ? tr('Nothing to recap yet.') : tr('Loading…')}</div>;
  }

  return (
    <>
      <div className="circle-top">
        {recap.anthem && (
          <div className="card circle-anthem">
            <span className="stats-overline">{anthemOf(recap.period)}</span>
            <div className="stats-top-song">
              <Disc size={72}><Music2 size={30} /></Disc>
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
        )}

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

      <div className="circle-lists">
        <RankCard title={tr('Songs')} icon={Music2} entries={recap.topTracks} />
        <RankCard title={tr('Artists')} icon={Mic2} entries={recap.topArtists} />
        <div className="card">
          <div className="card-title"><Users size={18} />{tr('Taste match')}</div>
          {recap.matrix.length === 0 ? (
            <div className="empty-hint">{tr('Nobody to compare yet.')}</div>
          ) : (
            <ul className="match-list">
              {recap.matrix.map(entry => (
                <li key={`${entry.a}-${entry.b}`} className="match-row">
                  <span className="match-pair">
                    <Avatar username={entry.a} size={30} />
                    <Avatar username={entry.b} size={30} />
                  </span>
                  <span className="match-bar"><span style={{ width: `${entry.score}%` }} /></span>
                  <span className="match-score">{entry.score}%</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
    </>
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

function RankCard({ title, icon: Icon, entries }) {
  const peak = entries[0]?.value || 1;
  return (
    <div className="card">
      <div className="card-title"><Icon size={18} />{title}</div>
      {entries.length === 0 ? (
        <div className="empty-hint">{tr('Nothing yet.')}</div>
      ) : (
        <ol className="rank-list">
          {entries.slice(0, 5).map((entry, index) => {
            const { title: name, artist } = splitTitle(entry.name);
            return (
              <li key={entry.name} className="rank-row">
                <span className="rank-fill" style={{ width: `${(entry.value / peak) * 100}%` }} />
                <span className="rank-n">{index + 1}</span>
                <span className="rank-text">
                  <span className="rank-name">{name}</span>
                  {artist && <span className="rank-sub">{artist}</span>}
                </span>
                <span className="rank-value">{entry.value}</span>
              </li>
            );
          })}
        </ol>
      )}
    </div>
  );
}
