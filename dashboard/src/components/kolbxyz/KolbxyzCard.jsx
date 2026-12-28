import { useEffect, useState } from 'react';
import { ExternalLink } from 'lucide-react';
import { kolbxyzConfig } from '../../kolbxyz.js';

/** In the settings of whoever signs in with kolbxyz, in place of the passphrase and the authenticator. */
export default function KolbxyzCard({ signIn }) {
  const [account, setAccount] = useState('');
  useEffect(() => {
    void kolbxyzConfig().then((config) => setAccount(config.account ?? ''));
  }, []);
  return (
    <div className="card">
      <div className="card-header">
        <div>
          <div className="card-title">Signing in</div>
          <div className="card-subtitle">You use your kolbxyz account, {signIn.linkedTo}.</div>
        </div>
        {account && (
          <a className="btn btn-secondary link-manage" href={`${account}/#security`} target="_blank" rel="noreferrer">
            <ExternalLink size={14} aria-hidden="true" /> Open my kolbxyz account
          </a>
        )}
      </div>
      <p className="form-hint">
        Your passkeys, your recovery code and your sign-ins are there.
        {signIn.hasPassphrase && ' Your passphrase no longer signs you in, but it still opens your encrypted backups: keep it.'}
      </p>
    </div>
  );
}
