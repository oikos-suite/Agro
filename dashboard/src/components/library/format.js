import { day, many, said, tr } from '../../language/tr.js';

/** `m:ss`, the way a track's length is read. */
export function formatClock(ms) {
  if (!ms) return '–';
  const total = Math.round(ms / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, '0')}`;
}

/** "about 1 hr 15 min", the way a whole playlist's length is read. */
export function formatTotal(ms) {
  const minutes = Math.round((ms || 0) / 60000);
  if (minutes < 60) return tr('{0} min', minutes);
  const hours = Math.floor(minutes / 60);
  return tr('about {0} hr {1} min', hours, minutes % 60);
}

export function formatDate(iso) {
  if (!iso) return '';
  return Number.isNaN(new Date(iso).getTime())
    ? ''
    : day(iso, { year: 'numeric', month: 'short', day: 'numeric' });
}

export const songCount = (n) => many(n, '{0} song', '{0} songs');

export const VISIBILITY_LABEL = {
  PRIVATE: said('Private playlist'),
  FRIENDS: said('Friends-only playlist'),
  PUBLIC: said('Public playlist')
};
