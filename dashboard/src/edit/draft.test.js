import { describe, expect, it } from 'vitest';
import { albumIdAfter, commonest, draftOf, edits, folderAfter, invalid, request, shared } from './draft.js';

const tags = (title, trackNo, extra = {}) => ({
  title, artist: 'Lumen Drift', album: 'Tidewater', albumArtist: null, trackNo, discNo: null, year: 2019, genre: 'Dream pop', ...extra,
});
const listing = {
  path: 'in',
  tracks: [
    { name: 'a.flac', path: 'in/a.flac', tags: tags('Low Tide', 1), durationMs: 1000 },
    { name: 'b.flac', path: 'in/b.flac', tags: tags('salt glass', 2, { genre: 'Pop' }), durationMs: 1000 },
    { name: 'c.flac', path: 'in/c.flac', tags: null, error: 'unreadable tags' },
  ],
};

describe('a draft of a folder', () => {
  it('shows the album fields the tracks share and leaves the rest blank', () => {
    const draft = draftOf(listing);
    expect(draft.album).toEqual({ album: 'Tidewater', albumArtist: '', year: '2019', genre: '' });
    expect(shared(listing.tracks.slice(0, 2), 'genre')).toBeNull();
    const artists = ['A', 'B feat. C', 'A', ''].map((artist) => ({ tags: { artist } }));
    expect(commonest(artists, 'artist')).toBe('A');
    expect(commonest([{ tags: {} }], 'artist')).toBe('');
    expect(draft.tracks.map((t) => t.fields.title)).toEqual(['Low Tide', 'salt glass']);
  });

  it('counts each edited field once, and says what it was', () => {
    const draft = draftOf(listing);
    draft.tracks[1].fields.title = 'Salt Glass';
    draft.album.genre = 'Dream pop';
    const found = edits(listing, draft, null);
    expect(found).toEqual([{ field: 'genre' }, { path: 'in/b.flac', field: 'title', before: 'salt glass' }]);
    expect(edits(listing, draft, { file: {} })).toHaveLength(3);
  });

  it('asks only for what changed, the album fields on every track', () => {
    const draft = draftOf(listing);
    draft.tracks[1].fields.title = 'Salt Glass';
    draft.album.year = '';
    const req = request(listing, draft, { organize: false, label: 'Edit' });
    expect(req.files).toEqual([
      { path: 'in/a.flac', tags: { year: 0 } },
      { path: 'in/b.flac', tags: { year: 0, title: 'Salt Glass' } },
    ]);
  });

  it('sends untouched tracks too when organizing, so every file is filed', () => {
    const req = request(listing, draftOf(listing), { organize: true, label: 'Edit' });
    expect(req.files.map((f) => f.path)).toEqual(['in/a.flac', 'in/b.flac']);
    expect(req.files.every((f) => Object.keys(f.tags).length === 0)).toBe(true);
  });

  it('refuses numbers that are not numbers', () => {
    const draft = draftOf(listing);
    draft.album.year = 'soon';
    draft.tracks[0].fields.trackNo = '-1';
    expect(invalid(draft)).toEqual(['year', 'trackNo']);
  });
});

describe('after a batch', () => {
  it('finds the folder the tracks move to, or keeps theirs', () => {
    const moves = [
      { kind: 'move', from: 'in/a.flac', to: 'Lumen Drift/Tidewater/01 - Low Tide.flac' },
      { kind: 'move', from: 'in/b.flac', to: 'Lumen Drift/Tidewater/02 - Salt Glass.flac' },
      { kind: 'move', from: 'in/folder.jpg', to: 'Lumen Drift/Tidewater/folder.jpg' },
    ];
    expect(folderAfter('in', moves, ['in/a.flac', 'in/b.flac'])).toBe('Lumen Drift/Tidewater');
    expect(folderAfter('in', moves.slice(0, 1), ['in/a.flac', 'in/b.flac'])).toBe('in');
  });

  it('names the album the index will know it by', () => {
    const draft = draftOf(listing);
    expect(albumIdAfter(draft)).toBe('Lumen Drift\u0001Tidewater');
    draft.album.albumArtist = 'Various';
    expect(albumIdAfter(draft)).toBe('Various\u0001Tidewater');
  });
});
