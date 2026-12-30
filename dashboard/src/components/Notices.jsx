import SecurityNudge from '../SecurityNudge.jsx';
import CameBack from './kolbxyz/CameBack.jsx';
import LinkNudge from './kolbxyz/LinkNudge.jsx';

/** What a page says before anything else: what a trip to the kolbxyz account came to, and how to be safer. */
export default function Notices({ page, username, isAdmin, signIn, came, error, onClose, onOpenSettings }) {
  return (
    <>
      <CameBack came={came} error={error} onClose={onClose} />
      {signIn?.enabled && !signIn.linkedTo && <LinkNudge username={username} signIn={signIn} />}

      {/* Settings has the two-factor card itself, so the suggestion would only repeat it there. A
          passkey is two factors already, so whoever signs in with kolbxyz needs no other. */}
      {page !== 'settings' && signIn && !signIn.enabled && (
        <SecurityNudge isAdmin={isAdmin} onOpenSettings={onOpenSettings} />
      )}
    </>
  );
}
