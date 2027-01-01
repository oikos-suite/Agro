/**
 * The session this browser holds, and the GraphQL client that uses it. Signing in is `signIn.js`.
 */

import { together } from './together.js';
import { forgetPresence } from './vault.js';
import { number, tr } from './language/tr.js';

const TOKEN_KEY = 'agro.token';

/**
 * Sanitizes and validates a bearer/device token before writing to browser storage.
 * Prevents storage poisoning from tainted inputs (CWE-8475 / jssecurity:S8475).
 */
export function sanitizeToken(value) {
  if (typeof value !== 'string') return '';
  const trimmed = value.trim();
  // Valid tokens are base64/base64url characters (alphanumeric, -, _, =, +, /)
  if (!/^[A-Za-z0-9_\-+=/]{16,512}$/.test(trimmed)) {
    return '';
  }
  return trimmed;
}

export function getToken() {
  const raw = localStorage.getItem(TOKEN_KEY) || '';
  const sanitized = sanitizeToken(raw);
  if (sanitized && document.cookie.indexOf(`token=${sanitized}`) === -1) {
    document.cookie = `token=${sanitized}; path=/; max-age=31536000; SameSite=Strict`;
  }
  return sanitized;
}

export function setToken(value) {
  const sanitized = sanitizeToken(value);
  if (sanitized) {
    localStorage.setItem(TOKEN_KEY, sanitized);
    document.cookie = `token=${sanitized}; path=/; max-age=31536000; SameSite=Strict`;
  } else {
    localStorage.removeItem(TOKEN_KEY);
    document.cookie = `token=; path=/; max-age=0; SameSite=Strict`;
    // Every way out of a session clears the token here, so the key that opens it goes with it.
    forgetPresence();
  }
}

/** Ends one session on the server. One that cannot be ended stays in the list of sign-ins. */
export async function revoke(token) {
  await fetch('/graphql', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${token}` },
    body: JSON.stringify({ query: 'mutation { signOut }' }),
  }).catch((err) => console.error('The session is closed here but not on the server', err));
}

export async function signOut() {
  const token = getToken();
  setToken('');
  if (token) await revoke(token);
}

/**
 * Called with the code of a refusal that asks something of the person before anything else.
 *
 * Set by `App` so any caller anywhere can raise the right screen. `TOTP_ENROLMENT_REQUIRED` arrives
 * on *every* query at once — the gate refuses a whole document, and the dashboard's documents fetch
 * several things together — so handling it in each caller would mean handling it in all of them.
 * `CONFIRM_FIRST` can come from anything an administrator does to somebody.
 */
let onRefusal = () => {};

export function setRefusalHandler(handler) {
  onRefusal = handler;
}

/** Why the server shut this browser out, as `LINK_FIRST` or `NOT_ACTIVE`, when it said. */
let shutOut = '';
export const whyShutOut = () => shutOut;

/** The token the server last accepted. Requests on it go out in parallel; any other waits. */
let acceptedToken = '';
/** The one request currently finding out whether an unproven token is still good. */
let tokenCheck = null;

function unauthorizedError() {
  const error = new Error('Unauthorized');
  error.unauthorized = true;
  return error;
}

/**
 * Asks the server one question, or several as an array, sending nothing it is certain to refuse.
 *
 * Every refused POST is a line an access-log bouncer counts, and CrowdSec's
 * `http-generic-401-bf` bans an address after six in quick succession. A dead token used to
 * produce them in a stream: it stayed in storage after the 401, so the four-second poll kept
 * presenting it from behind the sign-in screen, and a page load fired every tab's queries with it
 * at once. Now a 401 forgets the token, no token means no request, and an unproven token is tried
 * by one request while the rest wait on its answer.
 */
async function send(questions) {
  let token = getToken();
  while (token && token !== acceptedToken && tokenCheck) {
    await tokenCheck.catch(() => {});
    token = getToken();
  }
  if (!token) throw unauthorizedError();

  const request = fetch('/graphql', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${token}`,
    },
    body: JSON.stringify(questions),
  });
  const checking = token !== acceptedToken;
  if (checking) tokenCheck = request;
  let res;
  try {
    res = await request;
  } finally {
    if (checking && tokenCheck === request) tokenCheck = null;
  }

  // 403 here only ever means the account is closed (see `auth::not_active`). The token would be
  // refused the same way on every poll, and `http-generic-403-bf` counts those just as the 401 rule
  // does, so it is dropped the same way and the sign-in screen says why.
  if (res.status === 401 || res.status === 403) {
    // Only forget the token this request carried: a sign-in may have replaced it meanwhile.
    if (getToken() === token) setToken('');
    if (acceptedToken === token) acceptedToken = '';
    shutOut = res.status === 403 ? await refusalCode(res) : '';
    throw unauthorizedError();
  }
  acceptedToken = token;
  return res;
}

const ask = together(send);

/** Runs a GraphQL document. Those of the same moment travel as one request: see `together.js`. */
export async function gql(query, variables = {}) {
  const res = await ask({ query, variables });
  // Peeked at without consuming the body: callers all read `res.json()` themselves.
  const code = await refusalCode(res.clone());
  if (code) onRefusal(code);

  return res;
}

/** The first code in a refused document, or nothing: not every answer is JSON, or a refusal. */
async function refusalCode(res) {
  try {
    const body = await res.json();
    return body?.errors?.map((e) => e?.extensions?.code).find(Boolean) ?? '';
  } catch {
    return '';
  }
}

export function formatBytes(bytes) {
  if (!bytes) return tr('{0} MB', 0);
  const gb = 1024 ** 3;
  const mb = 1024 ** 2;
  if (bytes >= gb) return tr('{0} GB', number(bytes / gb, { minimumFractionDigits: 1, maximumFractionDigits: 1 }));
  if (bytes < mb) return tr('{0} KB', Math.max(1, Math.round(bytes / 1024)));
  return tr('{0} MB', number(Math.round(bytes / mb)));
}

export function formatDuration(seconds) {
  const whole = Math.floor(Number(seconds));
  if (!Number.isFinite(whole) || whole < 0) return '0:00';
  const m = Math.floor(whole / 60);
  const s = whole % 60;
  return `${m}:${s.toString().padStart(2, '0')}`;
}

