import { useState } from 'react';
import { answerWanda } from '../../kolbxyz.js';
import { leaveFor } from '../../leave.js';

/**
 * Whether to let Wanda in, asked here because this page is the only one that knows it is being
 * let in: without it, a link somebody sent would connect their phone here.
 */
export default function ConnectWanda({ device }) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [answered, setAnswered] = useState(null);

  async function answer(allow) {
    setBusy(true);
    setError('');
    try {
      const to = await answerWanda(allow);
      setAnswered({ to, allow });
      leaveFor(to);
    } catch (err) {
      setError(err.message);
      setBusy(false);
    }
  }

  if (answered) {
    return (
      <>
        <h2 className="link-title">{answered.allow ? 'Back to Wanda' : 'Nothing was connected'}</h2>
        <p className="link-lede" role="status">You can close this page. If Wanda did not open by itself, open it here.</p>
        <a className="auth-submit auth-sso" href={answered.to}>Open Wanda</a>
      </>
    );
  }
  return (
    <>
      <h2 className="link-title">Connect Wanda on this phone?</h2>
      <p className="link-lede">
        Wanda will sync your music, your listening and your backups through this Agro. Your other
        devices will see it as “{device}”. Only continue if you opened this yourself.
      </p>
      {error && <p className="auth-error" role="alert">{error}</p>}
      <div className="link-choices">
        <button type="button" className="auth-submit" disabled={busy} onClick={() => answer(true)}>Connect Wanda</button>
        <button type="button" className="auth-secondary" disabled={busy} onClick={() => answer(false)}>Not now</button>
      </div>
    </>
  );
}
