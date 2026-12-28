import { useState } from 'react';

/** Whose kolbxyz account this is, so nobody goes on with somebody else's. */
export default function WhoIsHere({ name, picture }) {
  const [missing, setMissing] = useState(false);
  return (
    <span className="link-who">
      {picture && !missing ? (
        <img src={picture} alt="" referrerPolicy="no-referrer" onError={() => setMissing(true)} />
      ) : (
        <span className="link-letter" aria-hidden="true">{name.slice(0, 1).toUpperCase()}</span>
      )}
      <span>Signed in with kolbxyz as {name}</span>
    </span>
  );
}
