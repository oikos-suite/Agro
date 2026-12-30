/**
 * What a server answers once people live on it: something on every page, for the tests that read
 * them all. To be given to `installFakeServer`, with `me` an administrator called kolb.
 */
const ago = (hours) => new Date(Date.now() - hours * 3600_000).toISOString();
const seconds = (iso) => Math.round(new Date(iso).getTime() / 1000);
const top = (...rows) => rows.map(([name, value]) => ({ name, value }));

const track = { id: 't1', title: 'Low Water', artist: 'Marlow Quay', album: 'Tidal', durationMs: 201_000, artworkUrl: null, coverKey: null };
const playlist = (id, userId, more) => ({
  id, userId, title: `List ${id}`, description: '', visibility: 'FRIENDS', editAccess: 'FRIENDS', myRole: 'OWNER', isFollowing: false,
  revision: 1, updatedAt: ago(30), itemCount: 1, totalDurationMs: 201_000,
  items: [{ ...track, id: `i-${id}`, addedBy: 'nova', addedAt: ago(50) }], ...more
});
const friend = (username, nowPlaying, more) => ({
  profile: { username, displayName: username, bio: '', avatarUrl: null, friendState: 'accepted', showNowPlaying: true, showStats: true, showActivity: true, ...more },
  nowPlaying
});
const song = (isPlaying, updatedAt) => ({ trackTitle: 'Low Water', artistName: 'Marlow Quay', albumName: 'Tidal', artworkUrl: '', isPlaying, updatedAt });
const person = (username, state, more) => ({ username, role: 'member', state, trust: 'trusted', quotaBytes: 512 * 1024 ** 2, ...more });
const backup = (id, hours) => ({
  id, createdAt: ago(hours), deviceId: 'd2', deviceName: 'Pocket', appVersion: '1.11.0', sealedBytes: 1_480_000, includesAccounts: true,
  sections: ['SETTINGS', 'HISTORY', 'LIBRARY', 'ACCOUNTS', 'MERGES', 'EPISODES'].map((name, count) => ({ name, count }))
});

export const HOUSE = {
  me: { username: 'kolb', role: 'admin' },
  activeNodes: [
    { deviceId: 'd1', clientType: 'wander-tui', petname: 'Salon', isOnline: true, lanAddress: '192.168.1.20', currentTrack: 'Low Water' },
    { deviceId: 'd2', clientType: 'wanda-android', petname: 'Pocket', isOnline: false, lanAddress: null, currentTrack: null }
  ],
  playbackHandoff: { ...song(true, ago(0)), positionMs: 1000, durationMs: 180_000, deviceId: 'd1', encryptedPayload: null },
  friends: [friend('nova', song(true, ago(0))), friend('otis', song(false, ago(5))), friend('lena', null, { showNowPlaying: false })],
  friendRequests: [{ username: 'odile', displayName: 'Odile', outgoing: false }, { username: 'hugo', displayName: 'Hugo', outgoing: true }],
  friendActivity: [
    { username: 'nova', at: ago(1), kind: 'ON_REPEAT', summary: '', artist: 'Marlow Quay', title: 'Low Water', count: 9 },
    { username: 'otis', at: ago(50), kind: 'MILESTONE', summary: '', artist: 'Marlow Quay', title: null, count: 1000 },
    { username: 'otis', at: ago(60), kind: 'NEW_FAVOURITE', summary: '', artist: 'Marlow Quay', title: null, count: 6 }
  ],
  circleRecap: {
    period: 'MONTH', members: ['kolb', 'nova', 'otis'],
    anthem: { title: 'Low Water', artist: 'Marlow Quay', plays: 64, byMember: top(['nova', 40], ['kolb', 24]) },
    topTracks: top(['Low Water — Marlow Quay', 64]), topArtists: top(['Marlow Quay', 142]),
    trendsetter: { username: 'nova', firsts: 4, examples: ['Low Water'] }, matrix: [{ a: 'kolb', b: 'nova', score: 78 }]
  },
  listeningStats: {
    secsToday: 6120, secsTotal: 171_000, playsTotal: 812, streak: 23, firstPlayedAt: seconds(ago(24_000)),
    topArtists: top(['Marlow Quay', 88]), topAlbums: top(['Tidal — Marlow Quay', 74]), topTracks: top(['Low Water — Marlow Quay', 31]), topGenres: top(['ambient', 40]),
    heatmap: Array.from({ length: 56 }, (_, day) => day * 90), byHour: Array.from({ length: 24 }, (_, hour) => hour * 60),
    byDevice: top(['Salon', 100_000], ['Pocket', 71_000])
  },
  agroWrapped: {
    totalMinutes: 26_790, totalPlays: 7600, totalArtists: 311, newArtistsCount: 57, activeDaysCount: 318, longestStreakDays: 64, topHourLocal: 21,
    byMonth: Array.from({ length: 12 }, (_, month) => month * 100), byHour: Array.from({ length: 24 }, (_, hour) => hour * 60),
    topArtists: top(['Marlow Quay', 88]), topTracks: top(['Low Water — Marlow Quay', 291]), topAlbums: top(['Tidal — Marlow Quay', 74]),
    topGenres: top(['ambient', 40]), byDevice: top(['Salon', 100_000], ['Pocket', 71_000])
  },
  playlists: [playlist('mine', 'kolb')],
  followedPlaylists: { playlists: [playlist('theirs', 'nova', { myRole: 'CONTRIBUTOR', isFollowing: true })], revokedIds: [] },
  playlist: playlist('mine', 'kolb'),
  playlistRevisions: [{ revision: 1, accessible: true }],
  libraryBrowse: [
    { id: 'al1', title: 'Tidal', subtitle: 'Marlow Quay', coverKey: null, trackCount: 1, presentOnDevice: true, sourceCount: 2 },
    { id: 'al2', title: 'Ebb', subtitle: 'Marlow Quay', coverKey: null, trackCount: 9, presentOnDevice: false, sourceCount: 1 }
  ],
  libraryAlbum: { id: 'al1', title: 'Tidal', artist: 'Marlow Quay', coverKey: null, year: 2024, totalDurationMs: 201_000, tracks: [{ ...track, trackNo: 1, discNo: 1 }] },
  appPasswords: [
    { id: 1, label: 'Salon', createdAt: ago(5000), lastUsedAt: ago(0) }, { id: 2, label: 'Pocket', createdAt: ago(900), lastUsedAt: ago(1) },
    { id: 3, label: 'Attic', createdAt: ago(900), lastUsedAt: ago(20) }, { id: 4, label: 'Shed', createdAt: ago(900), lastUsedAt: ago(200) },
    { id: 5, label: 'Boat', createdAt: ago(900), lastUsedAt: null }
  ],
  vaultBackups: [backup('b1', 9), backup('b2', 80)],
  vaultLimits: { keepPerAccount: 3, maxSealedBytes: 8 * 1024 ** 2 },
  links: [
    { id: 'k3', kind: 'SHARE', target: 'Low Water', url: 'https://agro.example/share/k3', label: 'Low Water', expiresAt: seconds(ago(-90)), clickCount: 14, lastClickedAt: seconds(ago(2)) },
    { id: 'old', kind: 'SHARE', target: 'Ebb', url: 'https://agro.example/share/old', label: 'Ebb', expiresAt: seconds(ago(90)), clickCount: 1, lastClickedAt: null },
    { id: 'sun', kind: 'SHORT', target: 'https://agro.example/listen?pl=mine', url: 'https://agro.example/s/sun', label: 'Sun', expiresAt: null, clickCount: 0, lastClickedAt: null }
  ],
  profile: { username: 'kolb', displayName: 'Kolb', bio: '', avatarUrl: '', showNowPlaying: true, showStats: true, discoverable: false, showActivity: true, popularOptIn: false },
  syncedSettings: { hasServerUrl: true, lyricsFetchOnline: true, streamFormat: 'FLAC', shareDomain: '', shareHosts: '', shareEnabled: true },
  hasTotp: false,
  totpStatus: { isEnabled: false, isAvailable: true },
  users: [person('kolb', 'active', { role: 'admin' }), person('nova', 'active'), person('lena', 'suspended')],
  pendingAccounts: [{ username: 'odile', createdAt: ago(3) }],
  invites: [
    { code: 'PLUM-9F3K', createdBy: 'kolb', createdAt: ago(24), expiresAt: ago(-100), maxUses: 25, usedCount: 7, revoked: false },
    { code: 'FERN-22QA', createdBy: 'kolb', createdAt: ago(240), expiresAt: null, maxUses: 1, usedCount: 1, revoked: false }
  ],
  plugins: [
    { id: 'jams', name: 'Jams', category: 'Social', description: 'Shared rooms where friends queue and vote on tracks, kept in step by a server-side clock.', target: 'server', isEnabled: true, isConnected: true, toggleable: true, endpoint: '', metadata: [{ key: 'Cost', value: 'A clock tick every two seconds for each live room' }] },
    { id: 'wanda-android', name: 'Wanda', category: 'Client', description: '', target: 'client', isEnabled: true, isConnected: true, toggleable: false, endpoint: '', metadata: [{ key: 'Version', value: '1.11.0' }] }
  ]
};

export const HOUSE_REST = {
  '/api/v1/setup-status': { body: { needsSetup: false } },
  '/api/v1/kolbxyz/config': { body: { enabled: false } },
  '/api/v1/oidc/config': { body: { enabled: false } },
  '/api/v1/edit/status': { body: { available: true, server: 'Navidrome', unlocked: true, serverUser: 'kolb' } },
  '/api/v1/edit/tidy': {
    body: {
      phase: 'idle', done: 0, total: 0, folder: '', cancelled: false, error: null,
      last: { finishedAt: Math.floor(Date.parse(ago(2)) / 1000), files: 1412, writable: true },
      kinds: [{ kind: 'splitAlbum', count: 2, fixable: 2 }, { kind: 'unreadable', count: 1, fixable: 0 }]
    }
  },
  '/api/v1/edit/tidy/findings': {
    body: {
      findings: ['Tidewater', 'Tidal'].map((album) => ({
        id: album, kind: 'splitAlbum', folder: `Marlow Quay/${album}`, title: '', album, albumArtist: 'Marlow Quay', files: 3, songs: 12,
        examples: [], copies: [], coverPx: null, error: null, coverKey: null, fix: { albumArtist: 'Marlow Quay', album },
        spellings: [{ albumArtist: 'Marlow Quay', album, songs: 9 }, { albumArtist: 'marlow quay', album, songs: 1 }]
      }))
    }
  },
  '/api/v1/popular': {
    body: { enabled: true, compared: true, tracks: [['Low Water', 1], ['Ebb', 4], ['Slack', null], ['Flood', 4]].map(([title, previous_rank], i) => ({ title, artist: 'Marlow Quay', album: 'Tidal', cover_url: null, count: 90 - i, previous_rank })) }
  }
};
