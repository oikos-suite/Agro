import { day, said, tr } from '../../language/tr.js';

/** Everything the Social tab shows, in one round trip. */
export const SOCIAL_DATA_QUERY = `query SocialData($days: Int, $limit: Int, $period: String) {
  friends {
    profile { username displayName bio avatarUrl friendState showNowPlaying showStats showActivity }
    nowPlaying { trackTitle artistName albumName artworkUrl isPlaying updatedAt }
  }
  friendRequests { username displayName outgoing }
  friendActivity(days: $days, limit: $limit) { username at kind summary artist title count }
  circleRecap(period: $period) {
    period
    members
    anthem { title artist plays byMember { name value } }
    topTracks { name value }
    topArtists { name value }
    trendsetter { username firsts examples }
    matrix { a b score }
  }
}`;

export function formatWhen(value) {
  if (!value) return '';
  const then = new Date(value);
  if (Number.isNaN(then.getTime())) return value;
  const seconds = Math.max(0, (Date.now() - then.getTime()) / 1000);
  if (seconds < 60) return tr('just now');
  if (seconds < 3600) return tr('{0}m ago', Math.floor(seconds / 60));
  if (seconds < 86400) return tr('{0}h ago', Math.floor(seconds / 3600));
  if (seconds < 7 * 86400) return tr('{0}d ago', Math.floor(seconds / 86400));
  return day(then);
}

const ANTHEMS = {
  WEEK: said('Anthem of the week'),
  MONTH: said('Anthem of the month'),
  YEAR: said('Anthem of the year'),
  ALL: said('Anthem of all time')
};
export const anthemOf = (period) => tr(ANTHEMS[period] ?? ANTHEMS.MONTH);
