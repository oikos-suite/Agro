import { useCallback, useEffect, useState } from 'react';
import { UserX, UserCheck, HardDrive, Sprout, Trash2 } from 'lucide-react';
import { gql } from '../api.js';
import Avatar from '../Avatar.jsx';
import { askText } from '../dialogs.js';
import { number, said, tr } from '../language/tr.js';

/**
 * Every account on the instance, and the things an administrator can do to one.
 *
 * These mutations all existed on the server with no way to reach them: an account could be
 * suspended, given a different storage quota, or deleted only by hand-writing GraphQL. The
 * approval queue above answers "should this person get in"; this answers everything after that.
 *
 * Creating accounts is deliberately absent — signup and invite codes are the only way in, so the
 * same username rules, rate limiting and approval apply to everybody.
 */
const USERS_QUERY = `{
  users { username role state trust quotaBytes }
  kolbxyzLinks { username name standing }
}`;

const SET_STATE = `mutation SetState($user: String!, $state: String!) {
  setAccountState(username: $user, state: $state) { username state }
}`;

const SET_QUOTA = `mutation SetQuota($user: String!, $bytes: Int!) {
  setAccountQuota(username: $user, quotaBytes: $bytes) { username quotaBytes }
}`;

const SET_TRUST = `mutation SetTrust($user: String!, $trust: String!) {
  setAccountTrust(username: $user, trust: $trust) { username trust }
}`;

const DELETE_ACCOUNT = `mutation DeleteAccount($user: String!) { deleteAccount(username: $user) }`;

const MB = 1024 * 1024;

const KOLBXYZ_SAYS = {
  suspended: said('Suspended by kolbxyz'),
  deleted: said('Deleted at kolbxyz'),
  unknown: said('Unknown to kolbxyz')
};

function stateTitle(isSelf, suspended, heldByKolbxyz) {
  if (isSelf) return tr('You cannot suspend yourself');
  if (!suspended) return tr('Suspend');
  return heldByKolbxyz ? tr('Closed at kolbxyz, which is where to open it again') : tr('Restore');
}

/** "Unlimited" is what a zero means, and an admin is never capped whatever the number says. */
function describeQuota(account) {
  if (account.role === 'admin' || !account.quotaBytes) return tr('Unlimited');
  return tr('{0} MB', number(Math.round(account.quotaBytes / MB)));
}

export default function AccountsPanel({ me, onUnauthorized }) {
  const [accounts, setAccounts] = useState([]);
  /** Who each one is at kolbxyz, by username, on a server that signs people in with it. */
  const [links, setLinks] = useState({});
  const nameOf = (account) => links[account.username]?.name ?? account.username;
  const [busy, setBusy] = useState(null);
  const [notice, setNotice] = useState('');

  const load = useCallback(async () => {
    try {
      const res = await gql(USERS_QUERY);
      const body = await res.json();
      setAccounts(body?.data?.users ?? []);
      setLinks(Object.fromEntries((body?.data?.kolbxyzLinks ?? []).map((link) => [link.username, link])));
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
    }
  }, [onUnauthorized]);

  useEffect(() => { void load(); }, [load]);

  async function run(key, query, variables, message) {
    setBusy(key);
    setNotice('');
    try {
      const res = await gql(query, variables);
      const body = await res.json();
      if (body?.errors?.length) throw new Error(tr(body.errors[0].message));
      if (message) setNotice(message);
      await load();
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
      else setNotice(err.message);
    } finally {
      setBusy(null);
    }
  }

  async function changeQuota(account) {
    const current = account.quotaBytes ? Math.round(account.quotaBytes / MB) : 0;
    const typed = await askText(tr('Storage for {0}, in MB', nameOf(account)), {
      text: tr('This caps the spool, where files wait while they pass from one device to another. 0 means unlimited.'),
      value: String(current)
    });
    if (typed === null) return;
    const mb = Number(typed);
    if (!Number.isFinite(mb) || mb < 0) {
      setNotice(tr('That is not a number of megabytes.'));
      return;
    }
    void run(account.username, SET_QUOTA, { user: account.username, bytes: Math.round(mb * MB) },
      mb === 0 ? tr('{0} now has no quota.', nameOf(account)) : tr('{0} now has a {1} MB quota.', nameOf(account), number(mb)));
  }

  async function remove(account) {
    // Typed, not clicked. This takes the account's devices, sessions, settings and credentials
    // with it, and there is no undo.
    const typed = await askText(tr('Erase {0} from this server?', nameOf(account)), {
      text: [
        tr('This removes their devices, saved session, synced settings and every sign-in. It cannot be undone.'),
        links[account.username] &&
          tr('Their kolbxyz account stays, so they could come back as someone new. To keep them out, suspend them instead.'),
        tr('Type {0} to confirm.', account.username)
      ].filter(Boolean).join('\n\n'),
      action: tr('Erase'),
      danger: true
    });
    if (typed !== account.username) return;
    void run(account.username, DELETE_ACCOUNT, { user: account.username },
      tr('{0} is erased from this server.', nameOf(account)));
  }

  return (
    <div className="card">
      <div className="card-header">
        <div className="card-title">{tr('People')}</div>
        <span className="feature-count">{accounts.length}</span>
      </div>

      {notice && <div className="inline-notice">{notice}</div>}

      <div className="person-grid">
        {accounts.map((account) => {
          const isSelf = account.username === me;
          const suspended = account.state === 'suspended';
          const link = links[account.username];
          const name = nameOf(account);
          // Closed over there, so opening it here would change nothing.
          const heldByKolbxyz = !!link && link.standing !== 'active';
          return (
            <div key={account.username} className={`person-card ${suspended ? 'is-suspended' : ''}`}>
              <Avatar username={account.username} size={56} />
              <span className="person-name">{name}</span>
              <span className="person-chips">
                {account.role === 'admin' && <span className="chip chip-primary">{tr('Admin')}</span>}
                {suspended && (
                  <span className="chip chip-error">{heldByKolbxyz ? tr(KOLBXYZ_SAYS[link.standing]) : tr('Suspended')}</span>
                )}
                {account.state === 'unlinked' && <span className="chip chip-pending">{tr('No kolbxyz account yet')}</span>}
                {account.trust === 'new' && <span className="chip chip-pending">{tr('New')}</span>}
                {account.state === 'pending' && <span className="chip chip-pending">{tr('Pending')}</span>}
                {isSelf && <span className="chip">{tr('You')}</span>}
              </span>
              {name.toLowerCase() !== account.username && (
                <span className="link-person" title={tr('What the server files them under')}>@{account.username}</span>
              )}
              <span className="person-quota"><HardDrive size={13} />{describeQuota(account)}</span>
              <div className="person-actions">
                {account.trust === 'new' && (
                  <button
                    className="icon-btn"
                    disabled={busy === account.username}
                    onClick={() => run(account.username, SET_TRUST, { user: account.username, trust: 'trusted' },
                      tr('{0} has no limits of a newcomer any more.', name))}
                    aria-label={tr('Lift the limits of {0}', name)}
                    title={tr('Lift the limits of a newcomer: less relayed music, fewer lookups and links')}
                  >
                    <Sprout size={16} />
                  </button>
                )}
                <button
                  className="icon-btn"
                  disabled={busy === account.username || account.role === 'admin'}
                  onClick={() => changeQuota(account)}
                  aria-label={tr('Change quota')}
                  title={account.role === 'admin' ? tr('An administrator is never capped') : tr('Change the storage quota')}
                >
                  <HardDrive size={16} />
                </button>
                {/* You cannot suspend or delete yourself: locking the only administrator out of
                    their own server is not a mistake worth making reachable in one click. */}
                <button
                  className="icon-btn"
                  disabled={busy === account.username || isSelf || (suspended && heldByKolbxyz)}
                  onClick={() => run(
                    account.username,
                    SET_STATE,
                    { user: account.username, state: suspended ? 'active' : 'suspended' },
                    suspended ? tr('{0} restored.', name) : tr('{0} suspended.', name)
                  )}
                  aria-label={suspended ? tr('Restore') : tr('Suspend')}
                  title={stateTitle(isSelf, suspended, heldByKolbxyz)}
                >
                  {suspended ? <UserCheck size={16} /> : <UserX size={16} />}
                </button>
                <button
                  className="icon-btn danger"
                  disabled={busy === account.username || isSelf}
                  onClick={() => remove(account)}
                  aria-label={tr('Erase from this server')}
                  title={isSelf ? tr('You cannot erase yourself') : tr('Erase from this server')}
                >
                  <Trash2 size={16} />
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
