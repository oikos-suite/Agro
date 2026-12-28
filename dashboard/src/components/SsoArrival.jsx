import { useEffect, useRef } from 'react';
import { Loader2 } from 'lucide-react';
import { openSsoSession } from '../signIn.js';

/** Whoever has just come back from single sign-on. There is nothing to ask them. */
export default function SsoArrival({ onSignedIn, onGiveUp }) {
  // Once: a session is given a single time, and React runs an effect twice in development.
  const asked = useRef(false);
  useEffect(() => {
    if (asked.current) return;
    asked.current = true;
    openSsoSession().then(onSignedIn, (err) => onGiveUp(err.message));
  }, [onSignedIn, onGiveUp]);

  return (
    <div className="auth-page" aria-busy="true">
      <Loader2 size={22} className="auth-spin" />
    </div>
  );
}
