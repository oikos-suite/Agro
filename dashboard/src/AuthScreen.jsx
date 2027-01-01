import { useState } from 'react';
import { Copy, Check, ArrowLeft, Loader2, KeyRound, ShieldCheck } from 'lucide-react';
import { login, TotpRequiredError } from './signIn.js';
import Field from './components/form/Field.jsx';
import TextInput from './components/form/TextInput.jsx';
import AgroLogo from './components/AgroLogo.jsx';
import { unlockPresence } from './vault.js';
import { copyText } from './clipboard.js';
import { rich, tr } from './language/tr.js';

/**
 * The whole of the signed-out experience: signing in, and creating an account.
 *
 * It is a separate component rather than a branch inside `App` because it is the only screen a
 * stranger ever sees. A public instance is judged here — this is the page someone lands on before
 * they have any reason to trust the server, and "type your four-word passphrase into this bare
 * input" was not an answer.
 *
 * The signup half exists because `/api/v1/signup` had no client at all. The account it creates is
 * usually `pending`, which is the part people get wrong: nothing is broken, an administrator has
 * simply not let them in yet, and the screen has to say so in those words.
 */
export default function AuthScreen({ onSignedIn, sso = { enabled: false }, ssoError, onDismissSsoError }) {
  const [mode, setMode] = useState('signin');
  const [username, setUsername] = useState('');
  const [passphrase, setPassphrase] = useState('');
  const [inviteCode, setInviteCode] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  /** Set once a signup succeeds. Holds the passphrase the server will never show again. */
  const [created, setCreated] = useState(null);
  const [copied, setCopied] = useState(false);
  /**
   * Set only after the passphrase has already been accepted. Showing the code field any earlier
   * would tell a stranger which usernames exist and which have a second factor.
   */
  const [needsCode, setNeedsCode] = useState(false);
  const [totpCode, setTotpCode] = useState('');
  /**
   * Which fields were filled in, then left. One that was only passed through is not wrong yet: the
   * first has the focus as the page opens, and saying so as it loses it moved the buttons below
   * from under the pointer that was pressing them.
   */
  const [touched, setTouched] = useState({});
  const touch = (event, name) => {
    if (event.target.value) setTouched((prev) => ({ ...prev, [name]: true }));
  };

  /** Another try: whatever the last one came back with is over. */
  function begin() {
    setBusy(true);
    setError('');
    onDismissSsoError?.();
  }

  async function handleSignIn(event) {
    event.preventDefault();
    if (!username.trim() || !passphrase) {
      setTouched({ username: true, passphrase: true });
      return;
    }
    begin();
    try {
      const session = await login(username, passphrase, needsCode ? totpCode : undefined);
      // The passphrase is in hand only now, so this is when what your devices seal can be opened.
      // A failure does not undo the sign-in: the dashboard works without it, as "Private Session".
      if (session.vaultSalt && session.vaultKeyWrapped) {
        await unlockPresence(passphrase, session.vaultSalt, session.vaultKeyWrapped)
          .catch(() => console.error('The vault key did not open with this passphrase'));
      }
      onSignedIn();
    } catch (err) {
      if (err instanceof TotpRequiredError) {
        // The passphrase was right. Ask for the code and keep everything else as it was, so the
        // second attempt can resend the passphrase without the user retyping it.
        setNeedsCode(true);
        setTotpCode('');
        setError(needsCode ? tr('That code was not accepted. Try the next one.') : '');
      } else {
        setNeedsCode(false);
        setError(err.message);
      }
    } finally {
      setBusy(false);
    }
  }

  async function handleSignUp(event) {
    event.preventDefault();
    begin();
    try {
      const res = await fetch('/api/v1/signup', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          username: username.trim(),
          ...(inviteCode.trim() ? { inviteCode: inviteCode.trim() } : {})
        })
      });
      const body = await res.json().catch(() => ({}));
      if (!res.ok || !body.passphrase) {
        throw new Error(tr(body.error || 'That account could not be created'));
      }
      setCreated(body);
    } catch (err) {
      setError(err.message);
    } finally {
      setBusy(false);
    }
  }

  async function copyPassphrase() {
    if (!(await copyText(created.passphrase, tr('Copy your passphrase')))) return;
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  }

  // ── The one-time passphrase, after a successful signup ────────────────────────────────────
  if (created) {
    const pending = String(created.state).toLowerCase() === 'pending';
    return (
      <AuthShell subtitle={tr('Welcome, {0}', created.username)}>
        <p className="auth-lede">
          {rich('This is your passphrase. It is shown <b>once</b> — the server keeps only a hash of it and genuinely cannot show it again. Save it somewhere before you leave this page.')}
        </p>

        <div className="auth-passphrase">
          <code>{created.passphrase}</code>
          <button type="button" className="auth-copy" onClick={copyPassphrase} aria-label={tr('Copy passphrase')}>
            {copied ? <Check size={15} /> : <Copy size={15} />}
          </button>
        </div>

        {pending ? (
          <div className="auth-notice">
            {rich('<b>Waiting for approval.</b> This server reviews new accounts, so signing in will be refused until an administrator lets you in. Nothing is wrong — try again later.')}
          </div>
        ) : (
          <div className="auth-notice auth-notice-ok">
            {rich('<b>Your account is active.</b> Sign in with the passphrase above.')}
          </div>
        )}

        <button
          type="button"
          className="auth-submit"
          onClick={() => {
            setCreated(null);
            setMode('signin');
            setPassphrase('');
          }}
        >
          {tr('Continue to sign in')}
        </button>
      </AuthShell>
    );
  }

  const signingUp = mode === 'signup';

  // Client-side validation says only what the client can actually know: a field is empty, or a
  // code is not the shape a code has. Whether the credential is *right* is the server's answer,
  // and guessing at it here would either leak which usernames exist or contradict the response.
  const usernameError = touched.username && !username.trim() ? tr('Enter your username.') : '';
  const passphraseError = touched.passphrase && !passphrase ? tr('Enter your passphrase.') : '';
  const totpError =
    touched.totpCode && totpCode && !/^[0-9]{6}$|^[A-Za-z0-9-]{8,}$/.test(totpCode.trim())
      ? tr('Enter the 6-digit code, or one of your recovery codes.')
      : '';

  return (
    <AuthShell subtitle={signingUp ? tr('Create an account') : tr('Sign in to continue')}>
      <form onSubmit={signingUp ? handleSignUp : handleSignIn}>
        <Field id="auth-username" label={tr('Username')} error={usernameError}>
          {(field) => (
            <TextInput
              {...field}
              type="text"
              autoFocus
              autoComplete="username"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              onBlur={(e) => touch(e, 'username')}
              placeholder={tr('username')}
            />
          )}
        </Field>

        {signingUp ? (
          <>
            <Field id="auth-invite" label={tr('Invite code')} optional>
              {(field) => (
                <TextInput
                  {...field}
                  type="text"
                  value={inviteCode}
                  onChange={(e) => setInviteCode(e.target.value)}
                  placeholder={tr('skips the approval queue')}
                />
              )}
            </Field>
          </>
        ) : (
          <>
            <Field id="auth-passphrase" label={tr('Passphrase')} error={passphraseError}>
              {(field) => (
                <TextInput
                  {...field}
                  type="password"
                  autoComplete="current-password"
                  value={passphrase}
                  onChange={(e) => setPassphrase(e.target.value)}
                  onBlur={(e) => touch(e, 'passphrase')}
                  placeholder="four-word-pass-phrase"
                />
              )}
            </Field>

            {needsCode && (
              <>
                <Field
                  id="auth-totp"
                  label={<><ShieldCheck size={13} /> {tr('Authenticator code')}</>}
                  hint={tr('Lost your authenticator? Use one of your recovery codes here instead.')}
                  error={totpError}
                >
                  {(field) => (
                    <TextInput
                      {...field}
                      type="text"
                      autoFocus
                      inputMode="numeric"
                      autoComplete="one-time-code"
                      value={totpCode}
                      onChange={(e) => setTotpCode(e.target.value)}
                      onBlur={(e) => touch(e, 'totpCode')}
                      placeholder="123456"
                    />
                  )}
                </Field>
              </>
            )}
          </>
        )}

        {ssoError && <p className="auth-error" role="alert">{ssoError}</p>}
        {error && <p className="auth-error" role="alert">{error}</p>}

        <button type="submit" className="auth-submit" disabled={busy}>
          {busy && <Loader2 size={14} className="auth-spin" />}
          {signingUp ? tr('Create account') : tr('Log in')}
        </button>
      </form>

      <div className="auth-divider"><span>{tr('or')}</span></div>

      {sso.enabled && !signingUp && (
        <a className="auth-secondary auth-sso" href="/api/v1/oidc/start">
          <KeyRound size={14} /> {tr('Continue with {0}', sso.displayName)}
        </a>
      )}

      <button
        type="button"
        className="auth-secondary"
        onClick={() => {
          setMode(signingUp ? 'signin' : 'signup');
          setError('');
        }}
      >
        {signingUp ? (<><ArrowLeft size={14} /> {tr('Back to sign in')}</>) : tr('Create an account')}
      </button>
    </AuthShell>
  );
}

export function AuthShell({ subtitle, children }) {
  return (
    <div className="auth-page">
      <div className="auth-card">
        <div className="auth-brand">
          <AgroLogo size={52} />
          <span>Agro</span>
        </div>
        <p className="auth-subtitle">{subtitle}</p>
        {children}
      </div>
      <p className="auth-footnote">{tr('Your own instance. Your own music.')}</p>
    </div>
  );
}
