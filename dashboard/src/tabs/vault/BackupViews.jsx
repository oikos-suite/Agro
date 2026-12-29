import { Download, KeyRound, Lock, Smartphone, Trash2 } from 'lucide-react';
import { formatBytes } from '../../api.js';
import Disc from '../../expressive/Disc.jsx';
import { ago, sectionMeta } from './sections.js';
import { number, tr } from '../../language/tr.js';

/** The newest backup, large: when, from where, and what is inside, as icons with counts. */
export function BackupHero({ backup, busy, onDownload, onDelete }) {
  return (
    <div className="card backup-hero">
      <div className="backup-hero-head">
        <Disc size={76} className="backup-hero-shape">
          <Lock size={30} />
        </Disc>
        <div className="backup-hero-text">
          <span className="stats-overline">{tr('Latest backup')}</span>
          <span className="backup-hero-when">{ago(backup.createdAt)}</span>
          <span className="backup-hero-meta">
            <Smartphone size={14} />
            {backup.deviceName || backup.deviceId}
            {backup.appVersion && <> {tr('· Wanda {0}', backup.appVersion)}</>}
            {' · '}{formatBytes(backup.sealedBytes)}
          </span>
        </div>
        <div className="backup-actions">
          <button className="btn btn-primary" disabled={busy} onClick={() => onDownload(backup)}>
            <Download size={15} />{tr('Download')}
          </button>
          <button className="icon-btn danger" disabled={busy} onClick={() => onDelete(backup)} aria-label={tr('Delete')}>
            <Trash2 size={16} />
          </button>
        </div>
      </div>

      <div className="backup-sections">
        {backup.sections.map(section => {
          const { label, icon: Icon } = sectionMeta(section.name);
          return (
            <div key={section.name} className={`backup-section ${section.name === 'ACCOUNTS' ? 'is-sensitive' : ''}`}>
              <Icon size={20} />
              <span className="backup-section-count">{number(section.count)}</span>
              <span className="backup-section-label">{label}</span>
            </div>
          );
        })}
      </div>

      {backup.includesAccounts && (
        <p className="backup-note">
          <KeyRound size={14} /> {tr('Holds sign-ins, sealed like the rest. Your passphrase is what keeps them safe.')}
        </p>
      )}
    </div>
  );
}

/** How many of the kept slots are used, as pips, and the one thing to know about all of them. */
export function BackupSlots({ used, limits }) {
  const slots = limits?.keepPerAccount ?? used;
  return (
    <div className="card backup-slots">
      <div className="backup-pips" aria-label={tr('{0} of {1} kept', used, slots)}>
        {Array.from({ length: slots }, (_, index) => (
          <Disc key={index} size={34} className={index < used ? 'pip-on' : 'pip-off'} />
        ))}
      </div>
      <span className="backup-slots-label">{tr('{0} of {1} kept', used, slots)}</span>
      <span className="backup-slots-sub">
        <Lock size={13} /> {tr('Sealed on your phone. This server can’t open them.')}
        {limits && <> {tr('Up to {0} each.', formatBytes(limits.maxSealedBytes))}</>}
      </span>
    </div>
  );
}

/** An older backup, on one line. */
export function BackupRow({ backup, busy, onDownload, onDelete }) {
  return (
    <li className="backup-row">
      <Smartphone size={18} />
      <span className="backup-row-text">
        <span className="backup-row-when">{ago(backup.createdAt)}</span>
        <span className="backup-row-sub">{backup.deviceName || backup.deviceId} · {formatBytes(backup.sealedBytes)}</span>
      </span>
      <span className="backup-row-icons">
        {backup.sections.map(section => {
          const { label, icon: Icon } = sectionMeta(section.name);
          return <Icon key={section.name} size={15} aria-label={label} />;
        })}
      </span>
      <button className="icon-btn" disabled={busy} onClick={() => onDownload(backup)} aria-label={tr('Download')}>
        <Download size={16} />
      </button>
      <button className="icon-btn danger" disabled={busy} onClick={() => onDelete(backup)} aria-label={tr('Delete')}>
        <Trash2 size={16} />
      </button>
    </li>
  );
}
