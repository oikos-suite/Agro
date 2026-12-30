import { coverUrl } from '../../playlistApi.js';
import { tr } from '../../language/tr.js';
import { afterOf, factsOf, nowOf } from './words.js';

function Pane({ label, said, lines, after, children }) {
  return (
    <div className={`tidy-pane ${after ? 'after' : ''}`}>
      <small>{label}</small>
      {said && <b>{said}</b>}
      {lines.length > 0 && (
        <ul>
          {lines.map(({ number, name, more }, at) => (
            <li key={at}>
              {number && <i>{number}</i>}
              <span>{name}{more && <em>{more}</em>}</span>
            </li>
          ))}
        </ul>
      )}
      {children}
    </div>
  );
}

/** The files holding one recording, side by side, for the person to compare. */
function Copies({ copies }) {
  return (
    <ul className="tidy-copies">
      {copies.map((copy) => {
        const [format, ...facts] = factsOf(copy);
        return (
          <li key={copy.path} className="tidy-pane">
            <span className="tidy-format">{format}</span>
            <b>{facts.join(' · ')}</b>
            <span className="tidy-path">{copy.path}</span>
          </li>
        );
      })}
    </ul>
  );
}

/** What a problem looks like now, and what the fix makes of it. */
export default function TidyPanes({ finding }) {
  if (finding.kind === 'duplicate') {
    return (
      <>
        <Copies copies={finding.copies} />
        <p className="card-subtitle">{tr('Agro never deletes a file. If you want only one, remove the other from your music folder.')}</p>
      </>
    );
  }
  const now = nowOf(finding);
  return (
    <div className="tidy-split">
      <Pane label={tr('Now')} {...now}>
        {finding.kind === 'smallCover' && finding.coverKey
          && <img src={coverUrl(finding.coverKey)} alt="" width={Math.min(finding.coverPx, 160)} />}
      </Pane>
      {finding.fix && <Pane label={tr('After')} {...afterOf(finding)} after />}
    </div>
  );
}
