import { Clock, Flame, Music2, Radio } from 'lucide-react';
import { pictureOf } from '../../friends/look.js';
import { usePerson } from '../../friends/people.js';
import Disc from '../../expressive/Disc.jsx';
import { formatHours, formatHoursShort, periodDays, splitTitle } from './format.js';
import { many, number, tr } from '../../language/tr.js';

/** How many hues styles/tokens.css has for a split: they stay apart for colour-blind eyes too. */
const SERIES = 5;

/**
 * The period in one glance, after Wanda's stats screen: one huge figure and the song the period was
 * mostly about, where the listening happened as one split bar, and beside it the total time, with
 * the listener's own animal, and the daily average.
 */
export default function StatsSummary({ stats, period, deviceName, username }) {
  const { look } = usePerson(username);
  const days = periodDays(period, stats.firstPlayedAt);
  const perDay = stats.playsTotal / days;
  const top = stats.topTracks[0] ? splitTitle(stats.topTracks[0].name) : null;

  return (
    <div className="stats-summary">
      <div className="card stats-hero">
        <div className="stats-big">
          <span className="stats-big-number">{number(stats.playsTotal)}</span>
          <span className="stats-big-label">{many(stats.playsTotal, 'song played', 'songs played')}</span>
        </div>

        {top && (
          <div className="stats-top-song">
            <Disc size={64}>
              <Music2 size={26} />
            </Disc>
            <div className="stats-top-song-text">
              <span className="stats-overline">{tr('Top song')}</span>
              <span className="stats-top-title">{top.title}</span>
              {top.artist && <span className="stats-top-artist">{top.artist}</span>}
            </div>
            <span className="stats-top-count">×{stats.topTracks[0].value}</span>
          </div>
        )}

        <div className="stats-facts">
          <span className="stats-fact"><Flame size={15} />{many(stats.streak, '{0} day streak', '{0} day streak')}</span>
          <span className="stats-fact"><Clock size={15} />{tr('{0} today', formatHours(stats.secsToday))}</span>
          {stats.topGenres?.[0] && <span className="stats-fact"><Radio size={15} />{tr('Mostly {0}', stats.topGenres[0].name)}</span>}
        </div>

        {!deviceName && stats.byDevice.length > 0 && <DeviceSplit devices={stats.byDevice} />}
      </div>

      <div className="stats-tiles">
        <div className="stats-tile stats-tile-time">
          <span className="stats-tile-value">{formatHoursShort(stats.secsTotal)}</span>
          <span className="stats-tile-label">{tr('listened')}</span>
          {look && <img src={pictureOf(look, 'dance')} alt="" referrerPolicy="no-referrer" />}
        </div>
        <div className="stats-tile">
          <span className="stats-tile-value">{number(perDay, perDay >= 10 ? { maximumFractionDigits: 0 } : { minimumFractionDigits: 1, maximumFractionDigits: 1 })}</span>
          <span className="stats-tile-label">{tr('plays a day')}</span>
        </div>
      </div>
    </div>
  );
}

/**
 * Every device's share of the listening as one bar, with a legend under it. `format` names a
 * device's value in its tooltip: listening time here, plays in the year in review.
 */
export function DeviceSplit({ devices, format = formatHours }) {
  const total = devices.reduce((sum, d) => sum + d.value, 0) || 1;
  return (
    <div className="device-split">
      <div className="device-split-bar">
        {devices.map((device, index) => (
          <span
            key={device.name}
            className={`series-${(index % SERIES) + 1}`}
            style={{ flexGrow: device.value }}
            title={`${device.name} · ${format(device.value)}`}
          />
        ))}
      </div>
      <div className="device-split-legend">
        {devices.map((device, index) => (
          <span key={device.name}>
            <i className={`series-${(index % SERIES) + 1}`} />
            {device.name}
            <b>{Math.round((device.value / total) * 100)}%</b>
          </span>
        ))}
      </div>
    </div>
  );
}
