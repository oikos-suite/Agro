import { Mic2, Music2, Users } from 'lucide-react';
import Avatar from '../../Avatar.jsx';
import { splitTitle } from '../stats/format.js';
import { tr } from '../../language/tr.js';

/** What the circle played most, and how alike each pair of friends' taste is. */
export default function CircleLists({ recap }) {
  return (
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
