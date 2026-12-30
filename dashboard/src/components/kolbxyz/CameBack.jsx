import { CircleAlert, CircleCheck, X } from 'lucide-react';
import { said, tr } from '../../language/tr.js';

const WORDS = {
  confirmed: said('It is you. For the next five minutes, you can manage the people here.'),
  linked: said('Everything you had here now goes with your kolbxyz account. Sign in with it from now on.')
};

/** What a trip to the kolbxyz account came to, for somebody who is signed in. */
export default function CameBack({ came, error, onClose }) {
  const words = error || (WORDS[came] && tr(WORDS[came]));
  if (!words) return null;
  const Icon = error ? CircleAlert : CircleCheck;
  return (
    <div className="nudge came-back" role={error ? 'alert' : 'status'}>
      <Icon size={20} className="nudge-icon" aria-hidden="true" />
      <div className="nudge-text">{words}</div>
      <button type="button" className="nudge-close" onClick={onClose} aria-label={tr('Close')}>
        <X size={16} />
      </button>
    </div>
  );
}
