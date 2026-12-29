import { KeyRound } from 'lucide-react';
import { AuthShell } from '../../AuthScreen.jsx';
import { startAddress } from '../../kolbxyz.js';
import { tr } from '../../language/tr.js';

/**
 * The sign-in page of a server that hands signing in over to the kolbxyz account.
 *
 * One way in. Single sign-on stays beside it where it is on, because some people from before have
 * no passphrase: being signed in is all they can claim their things with.
 */
export default function SignIn({ sso, error }) {
  return (
    <AuthShell subtitle={tr('Sign in to continue')}>
      {error && <p className="auth-error" role="alert">{error}</p>}
      <a className="auth-submit auth-sso" href={startAddress()}>
        <KeyRound size={17} aria-hidden="true" /> {tr('Sign in with kolbxyz')}
      </a>
      <p className="link-aside">{tr('No kolbxyz account yet? The same button makes one.')}</p>
      {sso.enabled && (
        <a className="auth-secondary auth-sso link-other" href="/api/v1/oidc/start">
          {tr('Continue with {0}', sso.displayName)}
        </a>
      )}
    </AuthShell>
  );
}
