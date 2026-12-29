import { Check, CloudOff, Loader, RefreshCw, Ban } from 'lucide-react';
import { said, tr } from '../../language/tr.js';

const STATES = {
  synced: { icon: Check, label: said('Synced') },
  saving: { icon: Loader, label: said('Saving…') },
  stale: { icon: RefreshCw, label: said('Out of sync — refreshing') },
  error: { icon: CloudOff, label: said('Out of sync') },
  revoked: { icon: Ban, label: said('No longer shared') }
};

/** Where this copy stands against the server. Always visible, so a stale view is never mistaken for a current one. */
export default function SyncChip({ state, onRetry }) {
  const { icon: Icon, label } = STATES[state] ?? STATES.synced;
  const content = (
    <>
      <Icon size={12} />
      <span>{tr(label)}</span>
    </>
  );
  return state === 'error' && onRetry ? (
    <button type="button" className={`sync-chip ${state}`} onClick={onRetry} title={tr('Retry')}>
      {content}
    </button>
  ) : (
    <span className={`sync-chip ${state}`}>{content}</span>
  );
}
