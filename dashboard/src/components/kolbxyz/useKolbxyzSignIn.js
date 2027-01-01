import { useEffect, useState } from 'react';
import { getToken, gql } from '../../api.js';

const SIGN_IN = `query { kolbxyzSignIn { enabled linkedTo linkBy hasPassphrase } }`;

/** How the account that is signed in stands with kolbxyz, or null until the server has said. */
export function useKolbxyzSignIn() {
  const [signIn, setSignIn] = useState(null);
  useEffect(() => {
    if (!getToken()) return;
    gql(SIGN_IN)
      .then((res) => res.json())
      .then((body) => setSignIn(body?.data?.kolbxyzSignIn ?? null))
      .catch(() => setSignIn(null));
  }, []);
  return signIn;
}
