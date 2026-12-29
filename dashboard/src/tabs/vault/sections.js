import { History, KeyRound, Library, Merge, Podcast, Settings, Package } from 'lucide-react';
import { many, said, tr } from '../../language/tr.js';

/** What each section the app sends is called and drawn as. An unknown one keeps its own name. */
const SECTIONS = {
  SETTINGS: { label: said('Settings'), icon: Settings },
  ACCOUNTS: { label: said('Sign-ins'), icon: KeyRound },
  HISTORY: { label: said('History'), icon: History },
  LIBRARY: { label: said('Library'), icon: Library },
  MERGES: { label: said('Merges'), icon: Merge },
  EPISODES: { label: said('Podcasts'), icon: Podcast }
};

export function sectionMeta(name) {
  const known = SECTIONS[name];
  return known
    ? { ...known, label: tr(known.label) }
    : { label: name.charAt(0) + name.slice(1).toLowerCase(), icon: Package };
}

export function ago(iso) {
  const seconds = Math.max(0, (Date.now() - new Date(iso).getTime()) / 1000);
  if (seconds >= 86400) return many(Math.floor(seconds / 86400), '{0} day ago', '{0} days ago');
  if (seconds >= 3600) return many(Math.floor(seconds / 3600), '{0} hour ago', '{0} hours ago');
  if (seconds >= 60) return many(Math.floor(seconds / 60), '{0} minute ago', '{0} minutes ago');
  return tr('just now');
}
