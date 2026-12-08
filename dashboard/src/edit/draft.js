/**
 * The album editor's working copy: what the folder holds, what the person typed, and the request
 * that turns one into the other. Pure, so it is tested without a page.
 */

/** Fields set once for the whole album, written to every track. */
export const ALBUM_FIELDS = ['album', 'albumArtist', 'year', 'genre'];
/** Fields set per track. */
export const TRACK_FIELDS = ['trackNo', 'title', 'artist'];
const NUMBERS = new Set(['trackNo', 'year', 'discNo']);

const text = (value) => (value === null || value === undefined ? '' : String(value));

/** The value all tracks share, or `null` when they differ (the field then shows as "several"). */
export function shared(tracks, field) {
  const values = new Set(tracks.map((t) => text(t.tags?.[field])));
  return values.size === 1 ? [...values][0] : null;
}

/** The value most tracks give a field, or '' when none gives one; ties go to the first track's. */
export function commonest(tracks, field) {
  const counts = new Map();
  for (const t of tracks) {
    const value = text(t.tags?.[field]);
    if (value) counts.set(value, (counts.get(value) ?? 0) + 1);
  }
  let best = '';
  for (const [value, n] of counts) if (n > (counts.get(best) ?? 0)) best = value;
  return best;
}

/** A fresh draft of a folder listing: every field as text, as the inputs hold it. */
export function draftOf(listing) {
  const tracks = listing.tracks.filter((t) => t.tags);
  const album = {};
  for (const field of ALBUM_FIELDS) album[field] = shared(tracks, field) ?? '';
  return {
    album,
    tracks: tracks.map((t) => ({
      path: t.path,
      fields: Object.fromEntries(TRACK_FIELDS.map((f) => [f, text(t.tags[f])])),
    })),
  };
}

/** Whether `field` of the album was edited. A field the tracks disagree on counts once typed in. */
function albumChanged(listing, draft, field) {
  const tracks = listing.tracks.filter((t) => t.tags);
  const before = shared(tracks, field);
  return before === null ? draft.album[field] !== '' : draft.album[field].trim() !== before;
}

/** The edits a draft holds, one per field, for the change count and the "Was" lines. */
export function edits(listing, draft, cover) {
  const found = [];
  for (const field of ALBUM_FIELDS) {
    if (albumChanged(listing, draft, field)) found.push({ field });
  }
  const byPath = new Map(listing.tracks.map((t) => [t.path, t]));
  for (const track of draft.tracks) {
    const original = byPath.get(track.path);
    for (const field of TRACK_FIELDS) {
      const before = text(original?.tags?.[field]);
      if (track.fields[field].trim() !== before) found.push({ path: track.path, field, before });
    }
  }
  if (cover) found.push({ field: 'cover' });
  return found;
}

function value(field, raw) {
  const trimmed = raw.trim();
  if (!NUMBERS.has(field)) return trimmed;
  // 0 clears a number on the server, as "" clears text.
  if (trimmed === '') return 0;
  const n = Number.parseInt(trimmed, 10);
  return Number.isFinite(n) && n > 0 ? n : null;
}

/** Fields the person typed that the server would refuse, so Review can say so before asking it. */
export function invalid(draft) {
  const bad = [];
  if (value('year', draft.album.year) === null) bad.push('year');
  if (draft.tracks.some((t) => value('trackNo', t.fields.trackNo) === null)) bad.push('trackNo');
  return bad;
}

/** The `EditRequest` for a draft: only edited fields, so untouched tags stay exactly as they are. */
export function request(listing, draft, { organize, label }) {
  const albumPatch = {};
  for (const field of ALBUM_FIELDS) {
    if (albumChanged(listing, draft, field)) albumPatch[field] = value(field, draft.album[field]);
  }
  const changed = new Set(edits(listing, draft).map((e) => e.path).filter(Boolean));
  const files = draft.tracks
    .filter((t) => organize || changed.has(t.path) || Object.keys(albumPatch).length)
    .map((t) => {
      const original = listing.tracks.find((o) => o.path === t.path);
      const tags = { ...albumPatch };
      for (const field of TRACK_FIELDS) {
        if (t.fields[field].trim() !== text(original?.tags?.[field])) tags[field] = value(field, t.fields[field]);
      }
      return { path: t.path, tags };
    });
  return { label, files, organize };
}

/** Where the tracks will be once a previewed batch has run: the folder the cover goes in. */
export function folderAfter(folder, changes, trackPaths) {
  const tracks = new Set(trackPaths);
  const moved = changes.filter((c) => c.kind === 'move' && tracks.has(c.from));
  if (moved.length !== tracks.size) return folder;
  const targets = new Set(moved.map((c) => c.to.split('/').slice(0, -1).join('/')));
  return targets.size === 1 ? [...targets][0] : folder;
}

/** The album's id once its new tags are in the index: album artist (or artist), U+0001, album. */
export function albumIdAfter(draft) {
  const artist = draft.album.albumArtist.trim() || draft.tracks[0]?.fields.artist.trim() || '';
  return `${artist}\u0001${draft.album.album.trim()}`;
}
