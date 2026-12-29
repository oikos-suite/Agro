import { useState } from 'react';
import { Loader2 } from 'lucide-react';
import { startFresh } from '../../kolbxyz.js';
import { tr } from '../../language/tr.js';

/**
 * The one question for somebody this server does not know: whether something here is theirs.
 *
 * Asked rather than guessed: two people may well have the same name, and only the passphrase from
 * before can tell. The server stops asking once nothing is left that anybody could claim.
 */
export default function FirstTime({ canLink, signupsOpen, onBringOver, onStarted }) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  async function start() {
    setBusy(true);
    setError('');
    try {
      await onStarted(await startFresh());
    } catch (err) {
      setError(err.message);
      setBusy(false);
    }
  }

  return (
    <>
      <h2 className="link-title">{tr('Have you used Agro here before?')}</h2>
      <p className="link-lede">
        {canLink
          ? tr('Your listening, your playlists, your friends and your devices can come with you. This is only asked once.')
          : tr('You came in with your recovery code. To bring over what you already have here, sign in with your passkey instead.')}
        {!signupsOpen && <> {tr('This server is not taking anyone new.')}</>}
      </p>
      {error && <p className="auth-error" role="alert">{error}</p>}
      <div className="link-choices">
        {canLink && (
          <button type="button" className="auth-submit" disabled={busy} onClick={onBringOver}>{tr('Yes, bring my things over')}</button>
        )}
        {signupsOpen && (
          <button type="button" className="auth-secondary" disabled={busy} onClick={start}>
            {busy && <Loader2 size={14} className="auth-spin" />} {tr('No, I’m new here')}
          </button>
        )}
      </div>
    </>
  );
}
