import { stepsOf } from '../friends/look.js';
import { usePerson } from '../friends/people.js';
import { formatWhen } from '../tabs/social/query.js';
import { tr } from '../language/tr.js';
import Dancer from './Dancer.jsx';

/** A friend on the person's planet, with their name and what they listen to at their feet. */
export default function Friend({ profile, nowPlaying, place }) {
  const { name, account, look } = usePerson(profile.username);
  const playing = !!nowPlaying?.isPlaying;

  return (
    <li className={`friend ${playing ? 'is-playing' : ''}`} style={place}>
      <Dancer
        look={look}
        dance={look && stepsOf(look)}
        artwork={playing ? nowPlaying.artworkUrl ?? '' : undefined}
        playing={playing}
        awake={!profile.showNowPlaying}
      />
      <span className="friend-words">
        {/* A kolbxyz account has one name. Anyone can take any display name on a local one, so its username is said too. */}
        <b title={account ? undefined : `@${profile.username}`}>{account ? name : profile.displayName || profile.username}</b>
        {playing
          ? <span title={`${nowPlaying.trackTitle} · ${nowPlaying.artistName}`}>{nowPlaying.trackTitle}</span>
          : <span>{quiet(profile, nowPlaying)}</span>}
      </span>
    </li>
  );
}

function quiet({ showNowPlaying }, nowPlaying) {
  if (!showNowPlaying) return tr('Keeps it private');
  return nowPlaying?.updatedAt ? formatWhen(nowPlaying.updatedAt) : tr('Not playing');
}
