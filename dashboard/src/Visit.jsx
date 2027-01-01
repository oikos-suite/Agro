import { useCallback, useEffect, useState } from 'react';
import { getToken, setRefusalHandler, signOut, whyShutOut } from './api.js';
import { useAccount } from './account/useAccount.js';
import Arrival from './components/kolbxyz/Arrival.jsx';
import { useKolbxyzSignIn } from './components/kolbxyz/useKolbxyzSignIn.js';
import SsoArrival from './components/SsoArrival.jsx';
import Dashboard from './Dashboard.jsx';
import EnrolTotpScreen from './EnrolTotpScreen.jsx';
import { usePerson } from './friends/people.js';
import { leaveToConfirm, wordsFor } from './kolbxyz.js';
import SignedOut from './SignedOut.jsx';

/** Who has just come back from signing in elsewhere, by what it left in the address. */
const ARRIVALS = { kolbxyz: Arrival, sso: SsoArrival };

/**
 * One person's time here: signing in when they have to, then the pages.
 *
 * `arrivedBy` and `refusal` are what a trip to sign in left in the address. `onStartOver` begins
 * another visit, for whoever this browser now holds a session of.
 */
export default function Visit({ arrivedBy = '', refusal = '', onStartOver }) {
  const [error, setError] = useState(refusal);
  const [came, setCame] = useState(arrivedBy);
  const [locked, setLocked] = useState(!getToken());
  /**
   * Raised by any query the server refuses until a second factor exists. Registered once, because
   * the refusal arrives on every query at once rather than on one screen.
   */
  const [needsEnrolment, setNeedsEnrolment] = useState(false);

  useEffect(() => {
    setRefusalHandler((code) => {
      if (code === 'TOTP_ENROLMENT_REQUIRED') setNeedsEnrolment(true);
      if (code === 'CONFIRM_FIRST') leaveToConfirm();
    });
  }, []);

  const letIn = useCallback(() => setLocked(false), []);
  // Stable, because the Library pages fetch in effects that depend on it and this component
  // re-renders on every poll.
  const lockOut = useCallback(() => {
    setLocked(true);
    if (whyShutOut()) setError(wordsFor(whyShutOut()));
  }, []);
  const giveUp = useCallback((why) => {
    setError(why);
    setCame('');
  }, []);

  const account = useAccount({ onAnswered: letIn, onUnauthorized: lockOut });
  const signIn = useKolbxyzSignIn();

  // What is the person's own on a page, the "colour" theme and the night's tint come from their planet.
  // Signed out, they are the little horse's, as on the website.
  const { look } = usePerson(account.username);
  useEffect(() => {
    const { style } = document.documentElement;
    style.setProperty('--tint', (!locked && look?.planet.page) || '');
    style.setProperty('--leaf', (!locked && look?.planet.leaf) || '');
  }, [look, locked]);

  // Before anything else: it may be Wanda that is waiting, whoever is signed in here.
  const JustBack = Object.hasOwn(ARRIVALS, came) ? ARRIVALS[came] : null;
  if (JustBack) return <JustBack onSignedIn={onStartOver} onGiveUp={giveUp} />;

  // Checked before `locked`, and before any tab renders: the account is authenticated but may do
  // nothing until it enrols, so every other screen would be empty.
  if (needsEnrolment && !locked) {
    return <EnrolTotpScreen onEnrolled={onStartOver} onSignedOut={onStartOver} />;
  }

  if (locked) {
    return (
      <SignedOut
        startNow={came === 'signin'}
        ssoError={error}
        onDismissSsoError={() => setError('')}
        onSignedIn={onStartOver}
      />
    );
  }

  return (
    <Dashboard
      account={account}
      signIn={signIn}
      came={came}
      error={error}
      onNoticed={() => giveUp('')}
      onSignOut={async () => {
        await signOut();
        setLocked(true);
      }}
      onUnauthorized={lockOut}
    />
  );
}
