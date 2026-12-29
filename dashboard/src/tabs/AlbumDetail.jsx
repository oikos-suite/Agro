import { useEffect, useState } from 'react';
import { ArrowLeft, Disc3, PencilLine } from 'lucide-react';
import { coverUrl, getAlbum } from '../playlistApi.js';
import DetailHero from '../components/library/DetailHero.jsx';
import TrackTable from '../components/library/TrackTable.jsx';
import { formatTotal, songCount } from '../components/library/format.js';
import AlbumEditor from '../edit/AlbumEditor.jsx';
import { editStatus } from '../edit/editApi.js';
import { tr } from '../language/tr.js';

/**
 * An album in the library, track by track. With the metadata editor set up, "Edit" opens it in
 * place: the same page, its fields turned into inputs (see `edit/AlbumEditor`).
 */
export default function AlbumDetail({ id, username, onBack, onOpen, onUnauthorized }) {
  const [album, setAlbum] = useState(undefined);
  const [error, setError] = useState('');
  const [editable, setEditable] = useState(false);
  const [editing, setEditing] = useState(false);
  const [version, setVersion] = useState(0);

  // Whether this server can edit at all; the unlock itself happens once "Edit" is pressed.
  useEffect(() => {
    let live = true;
    editStatus()
      .then((status) => live && setEditable(status.available))
      .catch(() => live && setEditable(false));
    return () => {
      live = false;
    };
  }, []);

  useEffect(() => {
    let live = true;
    getAlbum(username, id)
      .then((found) => live && setAlbum(found))
      .catch((failure) => {
        if (failure.unauthorized) onUnauthorized?.();
        else if (live) setError(failure.message);
      });
    return () => {
      live = false;
    };
  }, [username, id, onUnauthorized, version]);

  const back = (
    <button type="button" className="pill-btn detail-back" onClick={onBack}>
      <ArrowLeft size={14} /> {tr('Library')}
    </button>
  );

  if (!album) {
    return (
      <div>
        {back}
        <div className="empty-hint">
          {error || (album === null ? tr('This album is no longer in your library.') : tr('Loading…'))}
        </div>
      </div>
    );
  }

  const cover = album.coverKey ? coverUrl(album.coverKey) : null;
  if (editing) {
    return (
      <div>
        <AlbumEditor albumId={id} coverSrc={cover} back={back} onClose={() => setEditing(false)}
          onApplied={(nextId) => {
            setEditing(false);
            if (nextId === id) setVersion((v) => v + 1);
            else onOpen(nextId);
          }} />
      </div>
    );
  }

  const multiDisc = new Set(album.tracks.map((t) => t.discNo ?? 1)).size > 1;
  const rows = album.tracks.map((track, index) => ({
    key: track.id,
    number: track.trackNo ? (multiDisc ? `${track.discNo ?? 1}.${track.trackNo}` : track.trackNo) : index + 1,
    title: track.title,
    artist: track.artist,
    durationMs: track.durationMs
  }));

  return (
    <div>
      {back}
      <DetailHero
        cover={cover ? <img src={cover} alt="" /> : <Disc3 size={56} />}
        kind="Album"
        title={album.title}
        byline={
          <>
            <strong>{album.artist}</strong>
            {album.year && <span>· {album.year}</span>}
            <span>· {songCount(album.tracks.length)}, {formatTotal(album.totalDurationMs)}</span>
          </>
        }
      />
      <div className="detail-actions">
        {editable && (
          <button type="button" className="pill-btn" onClick={() => setEditing(true)}>
            <PencilLine size={16} /> {tr('Edit')}
          </button>
        )}
      </div>
      <TrackTable rows={rows} columns={{ art: false }} />
    </div>
  );
}
