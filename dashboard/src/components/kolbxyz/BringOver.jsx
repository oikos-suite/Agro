import { useState } from 'react';
import { ArrowLeft, Loader2, ShieldCheck } from 'lucide-react';
import Field from '../form/Field.jsx';
import TextInput from '../form/TextInput.jsx';
import { bringOver } from '../../kolbxyz.js';
import { TotpRequiredError } from '../../signIn.js';
import { tr } from '../../language/tr.js';

/** Claims what somebody had here before, with its passphrase, for the last time it signs anyone in. */
export default function BringOver({ username: suggested, onDone, onBack }) {
  const [username, setUsername] = useState(suggested);
  const [passphrase, setPassphrase] = useState('');
  const [code, setCode] = useState('');
  /** Set once the passphrase is accepted, and no sooner: it would tell who has a second factor. */
  const [needsCode, setNeedsCode] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  async function claim(event) {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      await onDone(await bringOver(username, passphrase, code), passphrase);
    } catch (err) {
      if (err instanceof TotpRequiredError) {
        setError(needsCode ? tr('That code was not accepted. Try the next one.') : '');
        setNeedsCode(true);
        setCode('');
      } else {
        setError(err.message);
      }
      setBusy(false);
    }
  }

  return (
    <form onSubmit={claim}>
      <Field id="link-username" label={tr('Your username here')}>
        {(field) => (
          <TextInput
            {...field}
            type="text"
            autoFocus={!suggested}
            autoComplete="username"
            placeholder="username"
            value={username}
            onChange={(e) => setUsername(e.target.value)}
          />
        )}
      </Field>
      <Field
        id="link-passphrase"
        label={tr('Passphrase')}
        hint={tr('Keep it somewhere safe: it still opens your encrypted backups.')}
      >
        {(field) => (
          <TextInput
            {...field}
            type="password"
            autoFocus={!!suggested}
            autoComplete="current-password"
            placeholder="four-word-pass-phrase"
            value={passphrase}
            onChange={(e) => setPassphrase(e.target.value)}
          />
        )}
      </Field>
      {needsCode && (
        <Field
          id="link-code"
          label={<><ShieldCheck size={13} /> {tr('Authenticator code')}</>}
          hint={tr('Lost your authenticator? Use one of your recovery codes here instead.')}
        >
          {(field) => (
            <TextInput
              {...field}
              type="text"
              autoFocus
              autoComplete="one-time-code"
              placeholder="123456"
              value={code}
              onChange={(e) => setCode(e.target.value)}
            />
          )}
        </Field>
      )}
      {error && <p className="auth-error" role="alert">{error}</p>}
      <div className="link-choices">
        <button type="submit" className="auth-submit" disabled={busy || !username.trim() || !passphrase.trim()}>
          {busy && <Loader2 size={14} className="auth-spin" />} {tr('Bring my things over')}
        </button>
        <button type="button" className="link-back" onClick={onBack}>
          <ArrowLeft size={14} aria-hidden="true" /> {tr('Back')}
        </button>
      </div>
    </form>
  );
}
