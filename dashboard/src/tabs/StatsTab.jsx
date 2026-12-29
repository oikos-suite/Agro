import { useCallback, useEffect, useState } from 'react';
import { CalendarDays, User, Users } from 'lucide-react';
import { gql } from '../api.js';
import StatsSummary from './stats/StatsSummary.jsx';
import StatsCharts from './stats/StatsCharts.jsx';
import StatsTopLists from './stats/StatsTopLists.jsx';
import PopularTab from './PopularTab.jsx';
import YearInReview from './stats/YearInReview.jsx';
import { monthNames } from './stats/format.js';
import SubTabs from '../expressive/SubTabs.jsx';
import { useSubPage } from '../expressive/useSubPage.js';
import { said, tr } from '../language/tr.js';

/**
 * What the whole fleet has been listening to, and — one switch over — what everyone on the server
 * has. Both are listening charts, so they share a tab.
 *
 * Each player used to keep its own statistics — the desktop client from a local history file, the
 * phone from its own database — so neither ever showed a true total and the two disagreed with
 * each other by construction. Everything here is computed from one table that every device reports
 * into, which is the entire point of centralising it.
 */
const STATS_QUERY = `query Stats($user: String!, $period: String, $device: String) {
  listeningStats(userId: $user, period: $period, deviceName: $device) {
    secsToday secsTotal playsTotal streak firstPlayedAt
    topArtists { name value }
    topAlbums { name value }
    topTracks { name value }
    topGenres { name value }
    heatmap
    byHour
    byDevice { name value }
  }
}`;

const PERIODS = [
  { id: 'WEEK', label: said('This week') },
  { id: 'MONTH', label: said('This month') },
  { id: 'YEAR', label: said('This year') },
  { id: 'ALL', label: said('All time') }
];

const SCOPES = [
  { id: 'me', label: said('You'), icon: User },
  { id: 'year', label: said('Year in review'), icon: CalendarDays },
  { id: 'everyone', label: said('Everyone'), icon: Users }
];

const THIS_YEAR = new Date().getFullYear();

const FIRST_PLAY_QUERY = `query FirstPlay($user: String!) {
  listeningStats(userId: $user, period: "ALL") { firstPlayedAt }
}`;

export default function StatsTab({ username, nodes = [], onUnauthorized }) {
  // `#/stats/everyone`, or the old `#/popular`, opens the server-wide chart.
  const [scope, setScope] = useSubPage('stats', ['me', 'year', 'everyone'], { popular: 'everyone' });
  const [year, setYear] = useState(THIS_YEAR);
  // 0 is the whole year.
  const [month, setMonth] = useState(0);
  // The year of the account's first play, which is as far back as the year list goes.
  const [firstYear, setFirstYear] = useState(THIS_YEAR);
  const [period, setPeriod] = useState('MONTH');
  const [device, setDevice] = useState('');
  const [stats, setStats] = useState(null);
  // The dropdown's options, kept separately from `stats.byDevice`.
  //
  // They cannot come from the response being displayed: that response is filtered by the very
  // device selected, so it comes back listing only that one and the dropdown collapses to a single
  // choice — you could pick a device, but never a different one without going via "All devices"
  // first. Only an unfiltered response knows the whole fleet, so only an unfiltered response is
  // allowed to update this.
  const [deviceOptions, setDeviceOptions] = useState([]);

  const displayName = useCallback((rawName) => {
    const match = nodes.find(n => n.petname === rawName || n.deviceId === rawName);
    return match?.petname || rawName;
  }, [nodes]);

  const load = useCallback(async () => {
    try {
      const res = await gql(STATS_QUERY, { user: username, period, device: device || null });
      const body = await res.json();
      const next = body?.data?.listeningStats ?? null;
      setStats(next);
      if (!device && next) setDeviceOptions(next.byDevice.map(entry => entry.name));
    } catch (error) {
      if (error.unauthorized) onUnauthorized?.();
    }
  }, [username, period, device, onUnauthorized]);

  useEffect(() => {
    if (scope !== 'me') return undefined;
    void load();
    // Statistics move slowly. A minute is frequent enough to feel live and rare enough not to
    // re-aggregate somebody's whole history every few seconds.
    const timer = setInterval(load, 60000);
    return () => clearInterval(timer);
  }, [load, scope]);

  useEffect(() => {
    if (scope !== 'year' || !username) return;
    gql(FIRST_PLAY_QUERY, { user: username })
      .then((res) => res.json())
      .then((body) => {
        const first = body?.data?.listeningStats?.firstPlayedAt;
        if (first) setFirstYear(new Date(first * 1000).getFullYear());
      })
      .catch((error) => { if (error.unauthorized) onUnauthorized?.(); });
  }, [scope, username, onUnauthorized]);

  const devices = Array.from(new Set([...nodes.map(n => n.petname).filter(Boolean), ...deviceOptions.map(displayName)]));
  const years = Array.from({ length: Math.max(1, THIS_YEAR - firstYear + 1) }, (_, i) => THIS_YEAR - i);
  const shown = stats && { ...stats, byDevice: stats.byDevice.map(d => ({ ...d, name: displayName(d.name) })) };

  return (
    <>
      <SubTabs pages={SCOPES} active={scope} onOpen={setScope}>
        {scope === 'me' && (
          <div className="stats-filters">
            <select className="pill-select" value={period} onChange={e => setPeriod(e.target.value)} aria-label={tr('Period')}>
              {PERIODS.map(p => <option key={p.id} value={p.id}>{tr(p.label)}</option>)}
            </select>
            <select className="pill-select" value={device} onChange={e => setDevice(e.target.value)} aria-label={tr('Device')}>
              <option value="">{tr('All devices')}</option>
              {devices.map(name => <option key={name} value={name}>{name}</option>)}
            </select>
          </div>
        )}
        {scope === 'year' && (
          <div className="stats-filters">
            <select className="pill-select" value={year} onChange={e => setYear(Number(e.target.value))} aria-label={tr('Year')}>
              {years.map(y => <option key={y} value={y}>{y}</option>)}
            </select>
            <select className="pill-select" value={month} onChange={e => setMonth(Number(e.target.value))} aria-label={tr('Month')}>
              <option value={0}>{tr('Whole year')}</option>
              {monthNames('long').map((name, i) => <option key={name} value={i + 1}>{name}</option>)}
            </select>
          </div>
        )}
      </SubTabs>

      {scope === 'year' && <YearInReview username={username} year={year} month={month} onUnauthorized={onUnauthorized} />}

      {scope === 'everyone' && <PopularTab />}

      {scope === 'me' && !shown && <div className="empty-hint">{tr('Nothing played yet. Play something in Wanda or Wander.')}</div>}

      {scope === 'me' && shown && (
        <>
          <StatsSummary stats={shown} period={period} deviceName={device} username={username} />
          <StatsCharts heatmap={shown.heatmap} byHour={shown.byHour} />
          <StatsTopLists stats={shown} />
        </>
      )}
    </>
  );
}
