import { EyeOff, Music2 } from 'lucide-react';
import Avatar from '../../Avatar.jsx';
import { usePerson } from '../../friends/people.js';
import { formatWhen } from './query.js';
import { tr } from '../../language/tr.js';

/**
 * Each friend as a line: their animal, wearing its headphones and nodding along when they are
 * listening, and beside it what they play, with its cover. Whoever listens now comes first.
 */
export default function FriendsGrid({ friends, loaded }) {
  if (friends.length === 0) {
    return (
      <div className="empty-hint friends-empty">
        <img src="/friends/dance-horse.webp" alt="" />
        <span>{loaded ? tr('No friends yet. Use Add friend, or add them from Wanda or Wander.') : tr('Loading…')}</span>
      </div>
    );
  }

  const playing = (friend) => !!friend.nowPlaying?.isPlaying;
  const ordered = [...friends].sort((a, b) => playing(b) - playing(a));

  return (
    <ul className="card friend-list">
      {ordered.map((friend) => (
        <FriendRow key={friend.profile.username} {...friend} playing={playing(friend)} />
      ))}
    </ul>
  );
}

function FriendRow({ profile, nowPlaying, playing }) {
  const { name, account } = usePerson(profile.username);
  return (
    <li className={`friend-row ${playing ? 'is-playing' : ''}`}>
      <Avatar username={profile.username} size={60} listening={playing} />
      <span className="friend-text">
        <span className="friend-line">
          <span className="friend-name">{account ? name : profile.displayName || profile.username}</span>
          {/* A kolbxyz account has one name. A local one has a display name too, and this tells them apart. */}
          {!account && <span className="friend-handle">@{profile.username}</span>}
        </span>
        {playing ? (
          <span className="friend-now">{nowPlaying.trackTitle} <span>· {nowPlaying.artistName}</span></span>
        ) : (
          <span className="friend-idle">
            {profile.showNowPlaying
              ? (nowPlaying?.updatedAt ? tr('Last heard {0}', formatWhen(nowPlaying.updatedAt)) : tr('Not playing'))
              : <><EyeOff size={15} />{tr('Keeps it private')}</>}
          </span>
        )}
        {profile.bio && <span className="friend-bio">{profile.bio}</span>}
      </span>
      {playing && (
        <span className="friend-cover">
          {nowPlaying.artworkUrl ? <img src={nowPlaying.artworkUrl} alt="" /> : <Music2 size={22} />}
        </span>
      )}
    </li>
  );
}
