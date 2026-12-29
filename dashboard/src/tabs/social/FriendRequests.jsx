import { useState } from 'react';
import { gql } from '../../api.js';
import Avatar from '../../Avatar.jsx';
import { usePerson } from '../../friends/people.js';
import { tr } from '../../language/tr.js';

const ACCEPT = `mutation Accept($name: String!) { acceptFriendRequest(username: $name) }`;
// Declining a request and cancelling one you sent are the same operation on the data.
const REMOVE = `mutation Remove($name: String!) { removeFriend(username: $name) }`;

/** Requests waiting on you first, then the ones you sent that are waiting on someone else. */
export default function FriendRequests({ requests, onChanged, onUnauthorized }) {
  const [busy, setBusy] = useState('');
  const [notice, setNotice] = useState('');
  if (requests.length === 0) return null;

  const incoming = requests.filter((r) => !r.outgoing);
  const outgoing = requests.filter((r) => r.outgoing);

  async function run(query, name) {
    setBusy(name);
    setNotice('');
    try {
      const res = await gql(query, { name });
      const body = await res.json();
      if (body?.errors?.length) throw new Error(tr(body.errors[0].message));
      if (Object.values(body?.data ?? {})[0] !== true) throw new Error(tr('That request is no longer open.'));
      onChanged?.();
    } catch (err) {
      if (err.unauthorized) onUnauthorized?.();
      else setNotice(err.message);
    } finally {
      setBusy('');
    }
  }

  return (
    <div className="card">
      {notice && <div className="inline-notice" role="status">{notice}</div>}
      <ul className="key-rows">
        {incoming.map((r) => (
          <RequestRow key={r.username} {...r}>
            <span className="friend-request-actions">
              <button className="btn btn-primary" disabled={busy === r.username} onClick={() => run(ACCEPT, r.username)}>{tr('Accept')}</button>
              <button className="btn btn-secondary" disabled={busy === r.username} onClick={() => run(REMOVE, r.username)}>{tr('Decline')}</button>
            </span>
          </RequestRow>
        ))}
        {outgoing.map((r) => (
          <RequestRow key={r.username} {...r}>
            <button className="btn btn-secondary" disabled={busy === r.username} onClick={() => run(REMOVE, r.username)}>{tr('Cancel')}</button>
          </RequestRow>
        ))}
      </ul>
    </div>
  );
}

function RequestRow({ username, displayName, outgoing, children }) {
  const { name, account } = usePerson(username);
  return (
    <li className="key-row">
      <Avatar username={username} size={52} />
      <span className="key-text">
        <span className="key-label">{account ? name : displayName || username}</span>
        {/* Anyone can take any display name on a local account, so the username says who it really is. */}
        <span className="key-sub">{!account && `@${username} · `}{outgoing ? tr('Not answered yet') : tr('Wants to be friends')}</span>
      </span>
      {children}
    </li>
  );
}
