import { formatClock } from '../components/library/format.js';
import Shape from './Shape.jsx';

const LABELS = { trackNo: 'track number', title: 'title', artist: 'artist' };

/** "Was …" under an edited row: what the file says now, so an edit never hides what it replaces. */
function was(rowEdits) {
  return rowEdits
    .map((e) => (e.before ? `${LABELS[e.field]} “${e.before}”` : `no ${LABELS[e.field]}`))
    .join(', ');
}

/**
 * The album's tracks, every field an input. Rows the person changed turn tonal and say what they
 * were; files whose tags could not be read are listed with why, and cannot be edited.
 */
export default function EditTracks({ listing, draft, edits, onField }) {
  const byPath = new Map(listing.tracks.map((t) => [t.path, t]));
  const unreadable = listing.tracks.filter((t) => !t.tags);
  return (
    <table className="track-table ed-tracks">
      <thead>
        <tr>
          <th className="track-num">#</th>
          <th>Title</th>
          <th className="track-duration">Time</th>
        </tr>
      </thead>
      <tbody>
        {draft.tracks.map((track) => {
          const rowEdits = edits.filter((e) => e.path === track.path);
          const set = (field) => (event) => onField(track.path, field, event.target.value);
          return (
            <tr key={track.path} className={rowEdits.length ? 'ed-changed' : ''}>
              <td className="track-num">
                <input className="ed-field ed-num" aria-label="Track number" inputMode="numeric"
                  value={track.fields.trackNo} onChange={set('trackNo')} />
              </td>
              <td>
                <div className="track-title">
                  <input className="ed-field" aria-label="Title" placeholder="No title" value={track.fields.title}
                    onChange={set('title')} />
                </div>
                <div className="track-artist">
                  <input className="ed-field" aria-label="Artist" placeholder="No artist" value={track.fields.artist}
                    onChange={set('artist')} />
                </div>
                {rowEdits.length > 0 && (
                  <span className="ed-was">
                    <Shape shape="sunny" size={16} /> Was {was(rowEdits)}
                  </span>
                )}
                <span className="ed-file">{track.path.split('/').pop()}</span>
              </td>
              <td className="track-duration">{formatClock(byPath.get(track.path)?.durationMs ?? 0)}</td>
            </tr>
          );
        })}
        {unreadable.map((t) => (
          <tr key={t.path} className="ed-unreadable">
            <td className="track-num">!</td>
            <td>
              <div className="track-title">{t.name}</div>
              <span className="ed-was">{t.error}</span>
            </td>
            <td className="track-duration" />
          </tr>
        ))}
      </tbody>
    </table>
  );
}
