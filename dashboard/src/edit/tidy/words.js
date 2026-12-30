/** What each kind of problem is called, why it is one, and what its card says. */
import {
  CalendarOff, CircleSlash, CopyX, Hash, ImageDown, ImageOff, Puzzle, Tag, UserX
} from 'lucide-react';
import { formatBytes } from '../../api.js';
import { formatClock, songCount } from '../../components/library/format.js';
import { many, number, said, tr } from '../../language/tr.js';

export const KINDS = {
  splitAlbum: {
    label: said('Album in pieces'), icon: Puzzle,
    why: said('One album under several names, so players show it as several')
  },
  duplicate: {
    label: said('Same recording twice'), icon: CopyX,
    why: said('Same artist, same title, same length')
  },
  missingCover: {
    label: said('Missing cover'), icon: ImageOff,
    why: said('No picture inside the files, and none beside them')
  },
  smallCover: {
    label: said('Small cover'), icon: ImageDown,
    why: said('Under 500 pixels, it looks blurred on a phone')
  },
  missingAlbumArtist: {
    label: said('No album artist'), icon: UserX,
    why: said('Players go by it to keep an album together')
  },
  missingTrackNumber: {
    label: said('No track number'), icon: Hash,
    why: said('Without one, the songs play in the wrong order')
  },
  missingYear: { label: said('No year'), icon: CalendarOff, why: said('It is left out when you sort by year') },
  missingGenre: { label: said('No genre'), icon: Tag, why: said('It is left out when you browse by genre') },
  unreadable: {
    label: said('Cannot be read'), icon: CircleSlash,
    why: said('Damaged, unfinished, or closed to Agro')
  }
};

/** What the problem is in: the album, or the folder of songs that name none. */
export const nameOf = ({ album, folder }) => album || folder || tr('Library root');
const fileOf = (path) => path.split('/').pop();

export function titleOf(finding) {
  const name = nameOf(finding);
  const { kind, fix } = finding;
  if (kind === 'splitAlbum') return tr('Put “{0}” back together', name);
  if (kind === 'duplicate') return many(finding.files, '{0} copy of “{1}”', '{0} copies of “{1}”', finding.title);
  if (kind === 'missingCover') return tr('Give “{0}” a cover', name);
  if (kind === 'smallCover') return tr('Give “{0}” a larger cover', name);
  if (kind === 'missingAlbumArtist') return fix ? tr('File “{0}” under {1}', name, fix.albumArtist) : tr('Say whom “{0}” is by', name);
  if (kind === 'missingTrackNumber') return tr('Number the songs of “{0}”', name);
  if (kind === 'missingYear') return tr('Give “{0}” its year', name);
  if (kind === 'missingGenre') return tr('Give “{0}” its genre', name);
  return tr('“{0}” cannot be read', fileOf(finding.examples[0]?.path || finding.folder));
}

const missing = ({ files, songs }) => (files === songs
  ? many(songs, '{0} song without one', 'All {0} songs are without one')
  : many(files, '{0} of {1} songs is without one', '{0} of {1} songs are without one', number(songs)));

/** The left pane: a line that says it, and the files or names behind it. */
export function nowOf(finding) {
  const { kind } = finding;
  if (kind === 'splitAlbum') {
    const names = finding.spellings.map((s) => ({ name: s.albumArtist, more: `${s.album} · ${songCount(s.songs)}` }));
    const others = finding.songs - finding.spellings.reduce((sum, s) => sum + s.songs, 0);
    if (others > 0) names.push({ name: many(others, 'and {0} song under other names', 'and {0} songs under other names') });
    return { said: '', lines: names };
  }
  if (kind === 'unreadable') return { said: '', lines: [{ name: finding.error }] };
  const files = finding.examples.map(({ path }) => ({ name: fileOf(path) }));
  const rest = finding.files - files.length;
  if (rest > 0) files.push({ name: many(rest, 'and {0} more', 'and {0} more') });
  if (kind === 'smallCover') return { said: tr('{0} pixels across', number(finding.coverPx)), lines: [] };
  return { said: missing(finding), lines: files };
}

/** The right pane, for a problem with a fix. */
export function afterOf(finding) {
  const { kind, fix, files } = finding;
  if (kind === 'splitAlbum') {
    return {
      said: tr('One album by {0}', fix.albumArtist),
      lines: [{ name: `${fix.album} · ${songCount(finding.songs)}` }, { name: tr('Each song keeps its own artist') }]
    };
  }
  if (kind === 'missingTrackNumber') {
    const lines = finding.examples.map(({ path, trackNo }) => ({ number: trackNo, name: fileOf(path) }));
    return { said: tr('Numbered as the files are named'), lines };
  }
  const value = fix.albumArtist ?? fix.genre ?? String(fix.year);
  const from = kind === 'missingAlbumArtist' ? tr('Whom players already file it under') : tr('As the rest of the album says');
  return { said: value, lines: [{ name: many(files, 'Written to {0} song', 'Written to {0} songs') }, { name: from }] };
}

/** A copy as its facts: "FLAC", "931 kbps", "31.2 MB", "4:12". */
export const factsOf = ({ path, bitrate, size, durationMs }) => [
  path.split('.').pop().toUpperCase(),
  bitrate && tr('{0} kbps', number(bitrate)),
  formatBytes(size),
  formatClock(durationMs)
].filter(Boolean);
