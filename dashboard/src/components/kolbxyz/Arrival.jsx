import { useCallback, useEffect, useRef, useState } from 'react';
import { Loader2 } from 'lucide-react';
import { AuthShell } from '../../AuthScreen.jsx';
import AuthStage from '../../expressive/AuthStage.jsx';
import { arrivalStep, openSession, takeBringing } from '../../kolbxyz.js';
import { unlockPresence } from '../../vault.js';
import BringOver from './BringOver.jsx';
import ConnectWanda from './ConnectWanda.jsx';
import FirstTime from './FirstTime.jsx';
import WhoIsHere from './WhoIsHere.jsx';
import { said, tr } from '../../language/tr.js';

const BLOCKED = {
  pending: said('An administrator of this server has to let you in first. Nothing is wrong: sign in again later.'),
  suspended: said('An administrator suspended you on this server, and only they can let you back in. The rest of your kolbxyz account is not concerned.')
};

/**
 * Whoever has just come back from the kolbxyz account, and what is left to ask them.
 *
 * The server decides what that is, one step at a time; most people are asked nothing, so nothing
 * but the wait is drawn until there is something to ask.
 */
export default function Arrival({ onSignedIn, onGiveUp }) {
  const [step, setStep] = useState(null);
  /** The username somebody is bringing their things over from; null while they are asked. */
  const [bringing, setBringing] = useState(null);

  const goTo = useCallback(async (next, passphrase) => {
    if (next.step !== 'ready') {
      setStep(next);
      return;
    }
    const session = await openSession();
    // Just typed to claim what was here, so what its devices seal can be opened without asking again.
    if (passphrase && session.vaultSalt && session.vaultKeyWrapped) {
      await unlockPresence(passphrase, session.vaultSalt, session.vaultKeyWrapped)
        .catch(() => console.error('The vault key did not open with this passphrase'));
    }
    onSignedIn();
  }, [onSignedIn]);

  // Once: a session is given a single time, and React runs an effect twice in development.
  const asked = useRef(false);
  useEffect(() => {
    if (asked.current) return;
    asked.current = true;
    setBringing(takeBringing() || null);
    arrivalStep().then(goTo).catch((err) => onGiveUp(err.message));
  }, [goTo, onGiveUp]);

  if (!step) {
    return (
      <div className="auth-page" aria-busy="true">
        <Loader2 size={22} className="auth-spin" />
      </div>
    );
  }

  return (
    <AuthStage>
      <Question step={step} bringing={bringing} onBringing={setBringing} onAnswered={goTo} />
    </AuthStage>
  );
}

function Question({ step, bringing, onBringing, onAnswered }) {
  const who = <WhoIsHere name={step.name} picture={step.picture} />;
  if (step.step === 'blocked') {
    return (
      <AuthShell subtitle={who}>
        <div className="auth-notice" role="status">{tr(BLOCKED[step.reason] ?? BLOCKED.suspended)}</div>
      </AuthShell>
    );
  }
  if (step.step === 'connect-wanda') {
    return <AuthShell subtitle={who}><ConnectWanda device={step.device} /></AuthShell>;
  }

  if (bringing !== null && step.canLink) {
    return (
      <AuthShell subtitle={tr('With the passphrase you used here, one last time')}>
        <BringOver username={bringing} onDone={onAnswered} onBack={() => onBringing(null)} />
      </AuthShell>
    );
  }
  return (
    <AuthShell subtitle={who}>
      <FirstTime {...step} onBringOver={() => onBringing('')} onStarted={onAnswered} />
    </AuthShell>
  );
}
