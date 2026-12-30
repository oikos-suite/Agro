import { useCallback, useEffect, useRef, useState } from 'react';
import { UserPlus } from 'lucide-react';
import { gql } from '../api.js';
import Section from '../expressive/Section.jsx';
import { useSectionLink } from '../expressive/useSectionLink.js';
import Scene from '../stage/Scene.jsx';
import { SOCIAL_DATA_QUERY } from './social/query.js';
import AddFriend from './social/AddFriend.jsx';
import FriendRequests from './social/FriendRequests.jsx';
import ActivityFeed from './social/ActivityFeed.jsx';
import CircleRecap from './social/CircleRecap.jsx';
import CircleLists from './social/CircleLists.jsx';
import { said, tr } from '../language/tr.js';

const WINDOWS = [
  { label: said('Last 7 days'), days: 7 },
  { label: said('Last 14 days'), days: 14 },
  { label: said('Last 30 days'), days: 30 }
];

const PERIODS = [
  { id: 'WEEK', label: said('This week') },
  { id: 'MONTH', label: said('This month') },
  { id: 'YEAR', label: said('This year') },
  { id: 'ALL', label: said('All time') }
];

/**
 * The home: the person on their planet with their friends around them, then, on a sheet over its foot,
 * who asks to be a friend, what they have all been up to, and what the circle shares. `children` is
 * said first on the sheet. `#/social/activity` and `#/social/circle` scroll to their part.
 */
export default function SocialTab({ username, handoff, nodes, onUnlocked, onUnauthorized, children }) {
  useSectionLink('social');
  const [days, setDays] = useState(14);
  const [period, setPeriod] = useState('MONTH');

  const [friends, setFriends] = useState([]);
  const [requests, setRequests] = useState([]);
  const [adding, setAdding] = useState(false);
  const form = useRef(null);
  const [feedItems, setFeedItems] = useState([]);
  const [recap, setRecap] = useState(null);
  const [loaded, setLoaded] = useState(false);

  const loadData = useCallback(async () => {
    try {
      const res = await gql(SOCIAL_DATA_QUERY, { days, limit: 60, period });
      const data = (await res.json())?.data;
      const rawFriends = data?.friends || [];
      setFriends(rawFriends.filter(f => f.profile?.friendState?.toLowerCase() === 'accepted'));
      setRequests(data?.friendRequests ?? []);
      setFeedItems(data?.friendActivity ?? []);
      setRecap(data?.circleRecap ?? null);
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
    } finally {
      setLoaded(true);
    }
  }, [days, period, onUnauthorized]);

  useEffect(() => {
    void loadData();
    const interval = setInterval(loadData, 20000);
    return () => clearInterval(interval);
  }, [loadData]);

  // The button is up in the sky and the form down on the sheet, which may be out of sight.
  useEffect(() => {
    if (adding) form.current.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }, [adding]);

  return (
    <>
      <Scene username={username} handoff={handoff} nodes={nodes} friends={friends} onUnlocked={onUnlocked}>
        <button type="button" className="scene-add" onClick={() => setAdding(true)} disabled={adding} aria-label={tr('Add friend')}>
          <UserPlus size={17} /> <span>{tr('Add friend')}</span>
        </button>
      </Scene>

      <div className="sheet">
        {children}
        {adding && (
          <div ref={form}>
            <AddFriend username={username} onClose={() => setAdding(false)} onAdded={loadData} onUnauthorized={onUnauthorized} />
          </div>
        )}
        <FriendRequests requests={requests} onChanged={loadData} onUnauthorized={onUnauthorized} />
        {loaded && friends.length === 0 && (
          <p className="empty-hint">{tr('No friends yet. Use Add friend, or add them from Wanda or Wander.')}</p>
        )}

        <div className="sheet-two">
          <Section
            id="activity"
            title={tr('Activity')}
            actions={
              <select className="pill-select" value={days} onChange={e => setDays(Number(e.target.value))} aria-label={tr('Window')}>
                {WINDOWS.map(w => <option key={w.days} value={w.days}>{tr(w.label)}</option>)}
              </select>
            }
          >
            <ActivityFeed items={feedItems} loaded={loaded} />
          </Section>
          <Section
            id="circle"
            title={tr('Circle')}
            actions={
              <select className="pill-select" value={period} onChange={e => setPeriod(e.target.value)} aria-label={tr('Period')}>
                {PERIODS.map(p => <option key={p.id} value={p.id}>{tr(p.label)}</option>)}
              </select>
            }
          >
            {recap?.anthem
              ? <CircleRecap recap={recap} />
              : <div className="empty-hint">{loaded ? tr('Nothing to recap yet.') : tr('Loading…')}</div>}
          </Section>
          {recap?.anthem && <CircleLists recap={recap} />}
        </div>
      </div>
    </>
  );
}
