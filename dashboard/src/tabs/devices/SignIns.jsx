import { KeyRound, Trash2 } from 'lucide-react';
import { day, tr } from '../../language/tr.js';

function when(iso) {
  if (!iso) return tr('never used');
  const seconds = Math.max(0, (Date.now() - new Date(iso).getTime()) / 1000);
  if (seconds < 90) return tr('used just now');
  if (seconds < 5400) return tr('used {0} min ago', Math.round(seconds / 60));
  if (seconds < 172800) return tr('used {0} h ago', Math.round(seconds / 3600));
  return tr('used {0} d ago', Math.round(seconds / 86400));
}

/** Every credential issued to the account, one per line, each revocable on its own. */
export default function SignIns({ appPasswords, busy, onRevoke }) {
  return (
    <div className="card">
      {appPasswords.length === 0 ? (
        <div className="empty-hint">{tr('No sign-ins.')}</div>
      ) : (
        <ul className="key-rows">
          {appPasswords.map(device => (
            <li key={device.id} className="key-row">
              <span className="key-icon"><KeyRound size={18} /></span>
              <span className="key-text">
                <span className="key-label">{device.label}</span>
                <span className="key-sub">
                  {tr('Since {0} · {1}', day(device.createdAt), when(device.lastUsedAt))}
                </span>
              </span>
              <button className="btn btn-danger" disabled={busy === device.id} onClick={() => onRevoke(device)}>
                <Trash2 size={14} />{busy === device.id ? tr('Revoking…') : tr('Revoke')}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
