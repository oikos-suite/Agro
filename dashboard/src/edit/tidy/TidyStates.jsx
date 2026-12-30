import { FolderSearch, RotateCcw, X } from 'lucide-react';
import { many, number, rich, tr } from '../../language/tr.js';
import { ago } from '../../tabs/vault/sections.js';
import TidyHero from './TidyHero.jsx';

/** Before the first check: what it looks at, and that it only looks. */
export function BeforeCheck({ username, onStart }) {
  return (
    <TidyHero username={username} asleep kind={tr('Tidy up')} title={tr('Let’s look through your music')}
      action={<button type="button" className="btn btn-primary" onClick={onStart}><FolderSearch size={20} /> {tr('Check my library')}</button>}>
      <p>{tr('Agro reads every song in the music folder and lists albums in pieces, copies, missing covers and gaps in the tags. It only reads: nothing changes until you accept a fix and apply it.')}</p>
    </TidyHero>
  );
}

const DOING = {
  counting: () => tr('Counting the songs…'),
  reading: ({ done, total }) => tr('{0} of {1} songs', number(done), number(total)),
  comparing: () => tr('Comparing what was read…')
};

/** While a check runs: how far it is, where it is, and the way to stop it. */
export function Checking({ username, status, onCancel }) {
  const { phase, done, total, folder } = status;
  const part = phase === 'comparing' ? 1 : phase === 'reading' && total ? done / total : 0;
  return (
    <TidyHero username={username} dancing kind={tr('Tidy up')} title={tr('Checking your music')}
      action={<button type="button" className="btn btn-secondary" onClick={onCancel}><X size={18} /> {tr('Stop')}</button>}>
      <div className="ed-progress" role="progressbar" aria-label={tr('Checking your music')} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(part * 100)}>
        <div className="ed-progress-fill moving" style={{ width: `${Math.max(3, part * 100)}%` }} />
      </div>
      <p className="tidy-doing"><b>{DOING[phase](status)}</b>{phase === 'reading' && <span className="tidy-path">{folder}</span>}</p>
      <p>{tr('You can leave this page, the check goes on.')}</p>
    </TidyHero>
  );
}

/** Nothing to tidy, or nothing in the folder at all. */
export function AllTidy({ username, last, onStart }) {
  const again = <button type="button" className="btn btn-secondary" onClick={onStart}><RotateCcw size={18} /> {tr('Check again')}</button>;
  const when = tr('Tidy up · checked {0}', ago(last.finishedAt * 1000));
  if (last.files === 0) {
    return (
      <TidyHero username={username} asleep kind={when} title={tr('There is no music in the folder')} action={again}>
        <p>{tr('Agro found no song there. If there should be some, check that the disk it is on is connected.')}</p>
      </TidyHero>
    );
  }
  return (
    <TidyHero username={username} dancing kind={when} title={tr('Everything is in its place')} action={again}>
      <p>{many(last.files, '{0} song looked at, and nothing to tidy.', '{0} songs looked at, and nothing to tidy.')}</p>
    </TidyHero>
  );
}

/** A server without a music folder to edit: what is missing, for whoever runs it. */
export function NotSetUp({ username, server }) {
  return (
    <TidyHero username={username} asleep kind={tr('Tidy up')} title={tr('There is no music folder to look through')}>
      <p>
        {server
          ? rich('Agro does not know where your music is. Set <code>AGRO_LIBRARY_ROOT</code> to the folder {0} reads, then restart Agro.', {}, server)
          : rich('Agro needs two settings: <code>AGRO_LIBRARY_ROOT</code>, the folder your music is in, and <code>AGRO_SUBSONIC_URL</code>, the address of the music server that reads it. Set them, then restart Agro.')}
      </p>
    </TidyHero>
  );
}
