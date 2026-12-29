/**
 * Signing in: with a passphrase, with single sign-on, and what every way in ends with.
 */
import { getToken, revoke, setToken } from './api.js';
import { tr } from './language/tr.js';

/**
 * Thrown when the passphrase was right but a second factor is still needed.
 *
 * A distinct type rather than a flag on a generic error so the sign-in screen can tell "ask for a
 * code" apart from "those credentials were refused" — showing the code field after a wrong
 * passphrase would be a way to find out which usernames have 2FA.
 */
export class TotpRequiredError extends Error {
  constructor(message) {
    super(tr(message || 'Enter the code from your authenticator'));
    this.name = 'TotpRequiredError';
    this.totpRequired = true;
  }
}

/**
 * Signs in, optionally with a second factor.
 *
 * One round trip, repeated: the first attempt goes without a code and may come back asking for one,
 * and the second sends the passphrase again alongside it. The passphrase has to be resent because
 * the vault envelope can only be handed over in a response the client receives while it still holds
 * it — see SECURITY.md.
 *
 * `label` names this device in the credential list. Without one every browser sign-in shows up as
 * "device", which makes the device list useless for the thing it exists for: telling two
 * credentials apart when revoking one.
 */
export async function login(username, passphrase, totpCode) {
  const res = await fetch('/api/v1/login', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      username: username.trim(),
      passphrase,
      label: deviceLabel(),
      ...(totpCode ? { totpCode: totpCode.trim() } : {}),
    }),
  });

  const data = await res.json().catch(() => ({}));
  if (!res.ok) {
    if (data.totpRequired) throw new TotpRequiredError(data.error);
    throw new Error(tr(data.error || 'Sign-in refused ({0})', res.status));
  }

  return keepSession({ username: username.trim(), ...data });
}

/** Keeps the session a sign-in was answered with, however it was made. */
export function keepSession(data) {
  const token = data.token || data.device_token || '';
  if (!token) throw new Error(tr('Server returned no token'));
  setToken(token);
  return {
    token,
    username: data.username,
    role: data.role || 'member',
    // Null on an account that has not enrolled a vault key. The client generates one and enrols it
    // sealed; the server never sees the key or the secret that wraps it.
    vaultSalt: data.vaultSalt ?? null,
    vaultKeyWrapped: data.vaultKeyWrapped ?? null,
    // True when this admin may do nothing but enrol a second factor.
    totpEnrolmentRequired: Boolean(data.totpEnrolmentRequired),
  };
}

/** Keeps a new session in place of the one this browser had, and ends that one. */
export async function changeSession(data) {
  const before = getToken();
  const session = keepSession(data);
  if (before && before !== session.token) await revoke(before);
  return session;
}

/** A human-recognisable name for this browser, for the device list. */
export function deviceLabel() {
  const agent = navigator.userAgent || '';
  const browser =
    /Firefox/.test(agent) ? 'Firefox'
    : /Edg\//.test(agent) ? 'Edge'
    : /Chrome/.test(agent) ? 'Chrome'
    : /Safari/.test(agent) ? 'Safari'
    : tr('Browser');
  const platform =
    /Android/.test(agent) ? 'Android'
    : /iPhone|iPad/.test(agent) ? 'iOS'
    : /Mac/.test(agent) ? 'macOS'
    : /Windows/.test(agent) ? 'Windows'
    : /Linux/.test(agent) ? 'Linux'
    : '';
  return platform ? tr('{0} on {1}', browser, platform) : browser;
}

/** Whether this server offers SSO, and what to call the button. */
export async function ssoConfig() {
  try {
    const res = await fetch('/api/v1/oidc/config');
    if (!res.ok) return { enabled: false };
    return await res.json();
  } catch {
    return { enabled: false };
  }
}

/**
 * Reads what single sign-on left in the address, and clears it: `{ came: 'sso' }` or `{ error }`.
 *
 * The address says that a sign-in ended and never whose, because anyone can write one.
 */
export function consumeSsoFragment() {
  const params = new URLSearchParams(window.location.hash.replace(/^#/, ''));
  const error = params.get('ssoError');
  if (!error && !params.has('sso')) return null;
  window.history.replaceState(null, '', window.location.pathname + window.location.search);
  return error ? { error: tr(error.slice(0, 256)) } : { came: 'sso' };
}

/**
 * Opens the session of the single sign-on that has just ended in this browser, which the server
 * knows by a cookie no script can read. See `src/oidc/arrived.rs`.
 */
export async function openSsoSession() {
  const res = await fetch('/api/v1/oidc/session', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: '{}'
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(tr(data.error || 'Sign-in refused ({0})', res.status));
  return changeSession(data);
}
