import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { FolderTree, ImageIcon, ShieldCheck } from 'lucide-react';
import UnlockCard from './UnlockCard.jsx';
import EditHero from './EditHero.jsx';
import CoverCard from './CoverCard.jsx';
import EditTracks from './EditTracks.jsx';
import EditToolbar from './EditToolbar.jsx';
import ReviewApply from './ReviewApply.jsx';
import { editStatus, listFolder, locateAlbum, lock } from './editApi.js';
import { ALBUM_FIELDS, albumIdAfter, commonest, draftOf, edits, invalid, request, shared } from './draft.js';
import { songCount } from '../components/library/format.js';
import { coverFrom, useCoverDrop } from './useCoverDrop.js';
import { number, rich, tr } from '../language/tr.js';

/**
 * The album page in edit mode: unlock with the music server, then edit the album's folder in place
 * (fields where the text was, a cover picker, file names tidied on request), review what the
 * server says will change, and apply it. The album is named by `albumId`, or by the `folder` it is in
 * for one the library index does not know.
 */
export default function AlbumEditor({ albumId, folder: only, coverSrc, back, doneLabel, onClose, onApplied }) {
  const [stage, setStage] = useState('loading');
  const [status, setStatus] = useState(null);
  const [folders, setFolders] = useState([]);
  const [folder, setFolder] = useState('');
  const [listing, setListing] = useState(null);
  const [draft, setDraft] = useState(null);
  const [past, setPast] = useState([]);
  const [organize, setOrganize] = useState(false);
  const [cover, setCover] = useState(null);
  const [showCovers, setShowCovers] = useState(false);
  const [review, setReview] = useState(null);
  const [error, setError] = useState('');
  const lastField = useRef('');

  const fail = useCallback((failure) => {
    if (failure.locked) setStage('locked');
    else setError(failure.message);
  }, []);

  const loadFolder = useCallback(async (path) => {
    setError('');
    try {
      const found = await listFolder(path);
      setFolder(path);
      setListing(found);
      setDraft(draftOf(found));
      setPast([]);
      setCover(null);
      setStage('edit');
    } catch (failure) {
      fail(failure);
    }
  }, [fail]);

  const open = useCallback(async () => {
    try {
      const found = await editStatus();
      setStatus(found);
      if (!found.available) return setStage('off');
      if (!found.unlocked) return setStage('locked');
      if (only !== undefined) return loadFolder(only);
      const located = await locateAlbum(albumId);
      setFolders(located.folders);
      if (located.folders.length === 0) return setStage('nowhere');
      return loadFolder(located.folders[0]);
    } catch (failure) {
      return fail(failure);
    }
  }, [albumId, only, loadFolder, fail]);

  useEffect(() => {
    open();
  }, [open]);

  const pick = useCallback((file) => {
    const checked = coverFrom(file);
    if (checked.error) return setError(checked.error);
    setError('');
    setShowCovers(true);
    return setCover(checked.cover);
  }, []);
  const drop = useCoverDrop(stage === 'edit', pick);

  const found = useMemo(() => (listing && draft ? edits(listing, draft, cover) : []), [listing, draft, cover]);

  const page = (body) => (
    <div>
      {back}
      {body}
    </div>
  );
  if (stage === 'loading') return page(<div className="empty-hint">{tr('Opening the album’s folder…')}</div>);
  if (stage === 'off') {
    return page(<div className="empty-hint">{tr('Editing is not set up on this server: it needs AGRO_SUBSONIC_URL and AGRO_LIBRARY_ROOT.')}</div>);
  }
  if (stage === 'locked') {
    return page(<UnlockCard server={status?.server || tr('music server')} onUnlocked={() => { setStage('loading'); open(); }} />);
  }
  if (stage === 'nowhere') {
    return page(<div className="empty-hint">{tr('None of this album\'s tracks are in the library folder, so there is nothing here to edit.')}</div>);
  }
  if (!listing || !draft) return page(<div className="ed-error" role="alert">{error}</div>);

  if (stage === 'review') {
    return (
      <ReviewApply title={draft.album.album || tr('Album')} heading={draft.album.album || tr('Album')} folder={folder} listing={listing}
        requests={review} cover={cover} serverUser={status?.serverUser} doneLabel={doneLabel || tr('Back to the album')}
        onBack={(ran) => (ran ? loadFolder(folder) : setStage('edit'))} onApplied={() => onApplied(albumIdAfter(draft))} />
    );
  }

  const remember = (key) => {
    if (lastField.current !== key) setPast((p) => [...p, draft]);
    lastField.current = key;
  };
  const setAlbum = (field, value) => {
    remember(`album:${field}`);
    setDraft((d) => ({ ...d, album: { ...d.album, [field]: value } }));
  };
  const setTrack = (path, field, value) => {
    remember(`${path}:${field}`);
    setDraft((d) => ({ ...d, tracks: d.tracks.map((t) => (t.path === path ? { ...t, fields: { ...t.fields, [field]: value } } : t)) }));
  };
  const undo = () => {
    lastField.current = '';
    setDraft(past[past.length - 1]);
    setPast((p) => p.slice(0, -1));
  };
  const toReview = () => {
    const bad = invalid(draft);
    if (bad.length) return setError(tr('Numbers only, above zero: check the {0}.', bad.map((f) => (f === 'year' ? tr('year') : tr('track numbers'))).join(tr(' and '))));
    setError('');
    const asked = request(listing, draft, { organize, label: tr('Edit {0}', draft.album.album || tr('album')) });
    setReview(asked.files.length > 0 ? [asked] : []);
    return setStage('review');
  };

  const readable = listing.tracks.filter((t) => t.tags);
  const several = Object.fromEntries(ALBUM_FIELDS.map((f) => [f, shared(readable, f) === null]));
  const formats = [...new Set(readable.map((t) => t.name.split('.').pop().toUpperCase()))].join(', ');
  const count = found.length + (organize ? 1 : 0);

  return (
    <div className={drop.dropping ? 'ed-dropping' : ''} {...drop.props}>
      {back}
      <div className="ed-signed">
        <ShieldCheck size={19} className="quiet-icon" />
        <span>{rich('Editing unlocked as <b>{0}</b>, admin of {1}.', {}, status?.serverUser, status?.server)}</span>
        <button type="button" className="pill-btn" onClick={async () => { await lock().catch(fail); setStage('locked'); }}>{tr('Lock')}</button>
      </div>
      {folders.length > 1 && (
        <div className="ed-row ed-tools">
          <span className="card-subtitle">{tr('This album is in {0} folders. Editing', number(folders.length))}</span>
          <div className="segmented" role="group" aria-label={tr('Folder')}>
            {folders.map((f) => (
              <button key={f} type="button" className={`segmented-btn ${f === folder ? 'active' : ''}`} onClick={() => loadFolder(f)}>{f || tr('Library root')}</button>
            ))}
          </div>
        </div>
      )}
      <EditHero draft={draft} several={several} artistHint={commonest(readable, 'artist')} coverSrc={cover?.url || coverSrc} coverLabel={cover ? tr('Your image') : tr('In the files')}
        onField={setAlbum} onCover={() => setShowCovers((s) => !s)} meta={`${songCount(readable.length)} · ${formats}`} />
      <div className="ed-row ed-tools">
        <div className="ed-row" role="group" aria-label={tr('Edit tools')}>
          <button type="button" className={`pill-btn ${showCovers ? 'primary' : ''}`} aria-pressed={showCovers} onClick={() => setShowCovers((s) => !s)}>
            <ImageIcon size={18} /> {tr('Cover')}
          </button>
          <button type="button" className={`pill-btn ${organize ? 'primary' : ''}`} aria-pressed={organize} onClick={() => setOrganize((o) => !o)}>
            <FolderTree size={18} /> {tr('File names')}
          </button>
        </div>
        {organize && <span className="card-subtitle ed-pop">{tr('Files move to Album Artist/Album/01 - Title, lyrics and cover along with them.')}</span>}
      </div>
      {error && <div className="ed-error" role="alert">{error}</div>}
      {showCovers && <CoverCard currentSrc={coverSrc} picked={cover} onPick={pick} onKeep={() => setCover(null)} />}
      <EditTracks listing={listing} draft={draft} edits={found} onField={setTrack} />
      <EditToolbar count={count} canUndo={past.length > 0} onUndo={undo} onDiscard={onClose} onReview={toReview} />
    </div>
  );
}
