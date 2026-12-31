import { Check, MoreHorizontal } from 'lucide-react';
import { ago } from '../vault/sections.js';
import { tr } from '../../language/tr.js';

/** Past this, a backup is too old to go back to without losing much. */
const OLD_BACKUP_MS = 30 * 86_400_000;

/** What is behind, in words, or nothing. Only a backup can be: the rest arrives as it happens. */
function behind({ devices, keepsBackups }, nodes) {
  if (!keepsBackups || !nodes.some((node) => node.clientType.toLowerCase().includes('wanda'))) return '';
  const latest = devices.map((device) => device.lastBackupAt).filter(Boolean).sort().at(-1);
  if (!latest) return tr('Your phone has no backup yet');
  return Date.now() - Date.parse(latest) > OLD_BACKUP_MS ? tr('The last backup was {0}', ago(latest)) : '';
}

/** Where every device stands, in one line, and the way to what is up to the person. */
export default function Standing({ synced, nodes }) {
  const late = behind(synced, nodes);
  if (late) {
    return (
      <a className="card standing" href="#/devices/backups">
        <span className="standing-sign"><MoreHorizontal size={24} strokeWidth={3.5} /></span>
        <span className="key-label">{late}</span>
      </a>
    );
  }
  return (
    <div className="card standing is-well">
      <span className="standing-sign"><Check size={24} strokeWidth={3.5} /></span>
      <span className="key-label">{tr('Everything is up to date')}</span>
    </div>
  );
}
