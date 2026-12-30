import { useState } from 'react';
import { FolderInput, Tags } from 'lucide-react';
import { number, said, tr } from '../language/tr.js';

const FIELD_NAMES = {
  title: said('Title'), artist: said('Artist'), album: said('Album'), albumArtist: said('Album artist'),
  trackNo: said('Track'), discNo: said('Disc'), year: said('Year'), genre: said('Genre'),
};
const shown = (value) => (value === null || value === undefined || value === '' ? tr('none') : String(value));

/** Files listed at once: tidying a whole library can change thousands. */
const FILES = 100;

function TagDiff({ change }) {
  const fields = Object.keys(FIELD_NAMES).filter((f) => shown(change.before[f]) !== shown(change.after[f]));
  return (
    <>
      <tr><td colSpan={4} className="ed-mono ed-diff-path">{change.path}</td></tr>
      {fields.map((f) => (
        <tr key={f}>
          <td className="ed-diff-field">{tr(FIELD_NAMES[f])}</td>
          <td><s>{shown(change.before[f])}</s></td>
          <td className="ed-diff-arrow">→</td>
          <td><b>{shown(change.after[f])}</b></td>
        </tr>
      ))}
    </>
  );
}

/** Tag changes by the folder their files are in, in the order they will run. */
function byFolder(retags) {
  const folders = new Map();
  for (const change of retags) {
    const folder = change.path.split('/').slice(0, -1).join('/');
    folders.set(folder, [...(folders.get(folder) ?? []), change]);
  }
  return [...folders];
}

/** Everything a review would write: the new cover, each file's tags before and after, the moves. */
export default function ReviewChanges({ heading, cover, retags, moves }) {
  const [files, setFiles] = useState(FILES);
  const rest = retags.length - files;
  return (
    <>
      <div className="ed-review-grid">
        {cover && (
          <div className="ed-diff ed-diff-cover">
            <img src={cover.url} alt="" className="ed-review-cover" />
            <div><b>{tr('New cover')}</b><div className="card-subtitle">{tr('Written beside the tracks and into each file.')}</div></div>
          </div>
        )}
        {byFolder(retags.slice(0, files)).map(([folder, changes]) => (
          <div key={folder} className="ed-diff">
            <div className="ed-row"><Tags size={18} className="quiet-icon" /><b>{heading || folder || tr('Library root')}</b></div>
            <table className="ed-diff-table">
              <tbody>{changes.map((c) => <TagDiff key={c.path} change={c} />)}</tbody>
            </table>
          </div>
        ))}
        {moves.length > 0 && (
          <div className="ed-diff">
            <div className="ed-row"><FolderInput size={18} className="quiet-icon" /><b>{tr('Files that move')}</b></div>
            {moves.map((m) => (
              <div key={m.from} className="ed-mono ed-move"><s>{m.from}</s><br />{m.to}</div>
            ))}
          </div>
        )}
      </div>
      {rest > 0 && (
        <button type="button" className="pill-btn" onClick={() => setFiles((n) => n + FILES)}>
          {tr('Show {0} more of {1}', number(Math.min(FILES, rest)), number(rest))}
        </button>
      )}
    </>
  );
}
