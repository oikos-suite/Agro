import { useEffect, useState } from 'react';
import { Loader2 } from 'lucide-react';
import AuthScreen from './AuthScreen.jsx';
import SetupScreen from './SetupScreen.jsx';
import SignIn from './components/kolbxyz/SignIn.jsx';
import AuthStage from './expressive/AuthStage.jsx';
import { kolbxyzConfig, startAddress } from './kolbxyz.js';
import { leaveFor } from './leave.js';
import { setupStatus, readSetupFragment, clearSetupFragment } from './setup.js';
import { ssoConfig } from './signIn.js';

/**
 * What a signed-out visitor sees: the first-run setup on a brand-new server, the sign-in page on
 * every other one, with the ways in this server has. Decided by the server, so a configured
 * instance never shows a setup screen.
 *
 * `startNow` is for somebody who pressed "Open" in their kolbxyz account: they asked already.
 */
export default function SignedOut({ startNow, ...props }) {
  // Read once, then scrubbed from the address bar in the effect below.
  const [linkedToken] = useState(readSetupFragment);
  const [server, setServer] = useState(null);

  useEffect(() => {
    clearSetupFragment();
    // Each of these answers "no" rather than rejecting.
    void Promise.all([setupStatus(), kolbxyzConfig(), ssoConfig()]).then(([needsSetup, kolbxyz, sso]) => {
      if (startNow && kolbxyz.enabled && !needsSetup) leaveFor(startAddress());
      setServer({ needsSetup, withKolbxyz: kolbxyz.enabled, sso });
    });
  }, [startNow]);

  if (server === null) {
    return (
      <div className="auth-page" aria-busy="true">
        <Loader2 size={22} className="auth-spin" />
      </div>
    );
  }
  return (
    <AuthStage>
      {server.needsSetup && <SetupScreen initialToken={linkedToken} onSignedIn={props.onSignedIn} />}
      {!server.needsSetup && (server.withKolbxyz
        ? <SignIn sso={server.sso} error={props.ssoError} />
        : <AuthScreen {...props} sso={server.sso} />)}
    </AuthStage>
  );
}
