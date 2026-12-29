import { useState } from 'react';
import { KeyRound, LockOpen } from 'lucide-react';
import Disc from '../expressive/Disc.jsx';
import { unlock } from './editApi.js';
import { tr } from '../language/tr.js';

/**
 * "Prove it's your server": signing in to the music server with an admin account. Agro checks it
 * with the server, uses the password once and keeps nothing; the grant it hands back lasts until
 * the tab closes.
 */
export default function UnlockCard({ server, onUnlocked }) {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  async function submit(event) {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      const unlocked = await unlock(username.trim(), password);
      setPassword('');
      onUnlocked(unlocked);
    } catch (failure) {
      setError(failure.message);
    } finally {
      setBusy(false);
    }
  }

  return (
    <form className="card ed-pop" onSubmit={submit}>
      <div className="ed-row ed-unlock-head">
        <Disc size={64} className="disc-pink"><KeyRound size={26} /></Disc>
        <div>
          <div className="ed-unlock-title">{tr('Prove it\'s your {0}', server)}</div>
          <div className="card-subtitle">
            {tr('Being signed in to Agro isn\'t enough to rewrite files everyone listens to. Sign in with an admin account of this server. Agro checks it with the server directly, uses the password once, and never stores it.')}
          </div>
        </div>
      </div>
      <div className="ed-unlock-fields">
        <div className="field">
          <label className="form-label" htmlFor="ed-user">{tr('{0} username', server)}</label>
          <input id="ed-user" className="form-input" autoComplete="username" value={username}
            onChange={(e) => setUsername(e.target.value)} required />
        </div>
        <div className="field">
          <label className="form-label" htmlFor="ed-pass">{tr('Password')}</label>
          <input id="ed-pass" className="form-input" type="password" autoComplete="current-password" value={password}
            onChange={(e) => setPassword(e.target.value)} required />
        </div>
      </div>
      {error && <div className="ed-error" role="alert">{error}</div>}
      <div className="ed-row">
        <button type="submit" className="btn btn-primary" disabled={busy}>
          <LockOpen size={18} /> {busy ? tr('Checking…') : tr('Unlock editing')}
        </button>
        <span className="card-subtitle ed-unlock-note">
          {tr('Stays unlocked until you close this tab. Every change is signed with this account in the history.')}
        </span>
      </div>
    </form>
  );
}
