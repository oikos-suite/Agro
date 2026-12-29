import { useCallback, useEffect, useState } from 'react';
import { UserPlus } from 'lucide-react';
import { gql } from '../api.js';
import Section from '../expressive/Section.jsx';
import { useSectionLink } from '../expressive/useSectionLink.js';
import { SOCIAL_DATA_QUERY } from './social/query.js';
import FriendsGrid from './social/FriendsGrid.jsx';
import AddFriend from './social/AddFriend.jsx';
import FriendRequests from './social/FriendRequests.jsx';
import ActivityFeed from './social/ActivityFeed.jsx';
import CircleRecap from './social/CircleRecap.jsx';
import { many, said, tr } from '../language/tr.js';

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
 * Friends, what they have been up to, and what the circle shares, on one page in that order: who is
 * listening now matters most, the recap least. `#/social/activity` and `#/social/circle` scroll to
 * their part.
 */
export default function SocialTab({ username, onUnauthorized }) {
  useSectionLink('social');
  const [days, setDays] = useState(14);
  const [period, setPeriod] = useState('MONTH');

  const [friends, setFriends] = useState([]);
  const [requests, setRequests] = useState([]);
  const [adding, setAdding] = useState(false);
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

  const listening = friends.filter(f => f.nowPlaying?.isPlaying).length;

  return (
    <>
      <Section
        id="friends"
        title={listening ? <>{tr('Friends')} <small>{many(listening, '{0} listening', '{0} listening')}</small></> : tr('Friends')}
        actions={!adding && (
          <button type="button" className="pill-btn" onClick={() => setAdding(true)}>
            <UserPlus size={14} /> {tr('Add friend')}
          </button>
        )}
      >
        {adding && <AddFriend username={username} onClose={() => setAdding(false)} onAdded={loadData} onUnauthorized={onUnauthorized} />}
        <FriendRequests requests={requests} onChanged={loadData} onUnauthorized={onUnauthorized} />
        <FriendsGrid friends={friends} loaded={loaded} />
      </Section>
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
        <CircleRecap recap={recap} loaded={loaded} />
      </Section>
    </>
  );
}
