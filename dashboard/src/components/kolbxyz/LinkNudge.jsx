import { Link2 } from 'lucide-react';
import { leaveToLink } from '../../kolbxyz.js';

const longDate = (iso) =>
  new Date(iso).toLocaleDateString(undefined, { day: 'numeric', month: 'long', year: 'numeric' });

/**
 * Asks somebody who was here before to go on with their kolbxyz account, while they are still in.
 *
 * It has no way to be put off: past the date nothing here opens until it is done.
 */
export default function LinkNudge({ username, signIn }) {
  return (
    <div className="nudge" role="note">
      <Link2 size={20} className="nudge-icon" aria-hidden="true" />
      <div className="nudge-text">
        <strong>Agro now uses your kolbxyz account.</strong>{' '}
        Everything you have here comes with you. It takes a minute, once.
        {signIn.linkBy && ` From ${longDate(signIn.linkBy)}, your devices stop syncing until it is done.`}
      </div>
      <button type="button" className="btn btn-primary nudge-action" onClick={() => leaveToLink(username, signIn)}>
        Use my kolbxyz account
      </button>
    </div>
  );
}
