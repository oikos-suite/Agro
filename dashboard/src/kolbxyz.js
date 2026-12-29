/**
 * Signing in through a kolbxyz account, on a server that hands that over to one.
 *
 * The browser leaves for the account and comes back with nothing but `#kolbxyz` in its address:
 * whoever arrived is known to this server by a cookie no script can read. These calls ask it what
 * is left to ask them. The server side is `src/kolbxyz/`.
 */
import { leaveFor, opensWanda } from './leave.js';
import { changeSession, deviceLabel, TotpRequiredError } from './signIn.js';
import { language, said, tr } from './language/tr.js';

const API = '/api/v1/kolbxyz';
/** Where to come back to after proving who one is. */
const BACK_KEY = 'agro.back';
/** A page of this dashboard, as the address names it: `#/library/album/3f2a`. */
const PAGE = /^#\/[\w\-./%~!*'()]{0,512}$/;
/** The username whose things are being brought over, when it was asked for from inside. */
const BRINGING_KEY = 'agro.bringing';

const WORDS = {
  off: said('This server does not sign in with kolbxyz.'),
  too_many: said('Too many tries. Wait a minute, then try again.'),
  start_again: said('That sign-in took too long or was already used. Start again.'),
  cancelled: said('You stopped before the end, so nothing changed.'),
  suspended: said('Your kolbxyz account is suspended, so it cannot sign you in here.'),
  away: said('The kolbxyz account did not answer. Try again in a moment.'),
  not_active: said('An administrator of this server has to let you in, or back in.'),
  not_proved: said('That needs your passkey, used just now. A recovery code is not enough.'),
  other_person: said('That was another kolbxyz account than the one you use here.'),
  closed: said('This server is not taking anyone new.'),
  already_linked: said('Either you already have your things here, or these belong to another kolbxyz account.'),
  broken: said('Something went wrong on this server. Try again.'),
  LINK_FIRST: said('This server uses kolbxyz accounts now. Sign in below, then bring over what you have here.'),
  NOT_ACTIVE: said('An administrator of this server has to let you in, or back in.')
};

/** What to tell somebody about a refusal, in this page's own words: codes can come in an address. */
export function wordsFor(code) {
  return tr(Object.hasOwn(WORDS, code) ? WORDS[code] : WORDS.broken);
}

export class Refused extends Error {
  constructor(code) {
    super(wordsFor(code));
    this.code = code;
  }
}

/** `{ enabled, account }`: whether this server signs in with kolbxyz, and where that is. */
export async function kolbxyzConfig() {
  try {
    const res = await fetch(`${API}/config`);
    return res.ok ? await res.json() : { enabled: false };
  } catch {
    // Without an answer there is no server to sign in to either way; the page says that itself.
    return { enabled: false };
  }
}

/** `address` when it is a page of this dashboard, and nothing when it is anything else. */
const pageOnly = (address) => (PAGE.test(address) ? address : '');

export const startAddress = () => `${API}/start?device=${encodeURIComponent(deviceLabel())}&lang=${language()}`;

/**
 * Reads what a trip to the kolbxyz account left in the address, and clears it.
 *
 * `{ came }` with `kolbxyz`, `signin`, `confirmed` or `linked`, or `{ error }` in words. Whoever
 * had gone to prove who they are is put back on the page they left.
 */
export function consumeKolbxyzFragment() {
  const params = new URLSearchParams(window.location.hash.replace(/^#/, ''));
  const came = ['kolbxyz', 'signin', 'confirmed', 'linked'].find((name) => params.has(name));
  const error = params.get('kolbxyzError');
  if (!came && !error) return null;

  const back = pageOnly(sessionStorage.getItem(BACK_KEY) ?? '');
  sessionStorage.removeItem(BACK_KEY);
  window.history.replaceState(null, '', window.location.pathname + window.location.search + back);
  return error ? { error: wordsFor(error) } : { came };
}

/** Goes to use the passkey, for something grave, and comes back to this very page. */
export function leaveToConfirm() {
  sessionStorage.setItem(BACK_KEY, pageOnly(window.location.hash));
  leaveFor(`${API}/confirm`);
}

/** Goes to tie what is here to a kolbxyz account. `signIn` is what the server says of it. */
export function leaveToLink(username, signIn) {
  if (!signIn.hasPassphrase) {
    // Nothing to claim it with but this very session, which the server asks about itself.
    leaveFor(`${API}/link`);
    return;
  }
  sessionStorage.setItem(BRINGING_KEY, username);
  leaveFor(startAddress());
}

/** The username somebody left to bring their things over from, once. */
export function takeBringing() {
  const username = sessionStorage.getItem(BRINGING_KEY) ?? '';
  sessionStorage.removeItem(BRINGING_KEY);
  return username;
}

async function ask(path, body) {
  const res = await fetch(`${API}${path}`, body && {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body)
  });
  const answer = await res.json().catch(() => ({}));
  if (res.ok) return answer;
  if (answer.totpRequired) throw new TotpRequiredError(answer.error);
  // A wrong passphrase is answered as it is at `/api/v1/login`: in words, without a code.
  if (answer.error && !Object.hasOwn(WORDS, answer.error)) throw new Error(tr(answer.error));
  throw new Refused(answer.error);
}

/** What to ask whoever has just come back. See `arrival` in `src/kolbxyz/arrival.rs`. */
export const arrivalStep = () => ask('/arrival');

/** They have nothing here to bring over. */
export const startFresh = () => ask('/create', {});

/** Claims what somebody had here before, under the username it was under. */
export const bringOver = (username, passphrase, totpCode) =>
  ask('/link', {
    username: username.trim(),
    passphrase,
    ...(totpCode ? { totpCode: totpCode.trim() } : {})
  });

/** Ends the sign-in with a session for this browser, in place of the one it had. */
export const openSession = async () => changeSession(await ask('/session', {}));

/** Says yes or no to Wanda. Resolves to the address that opens it, and to no other. */
export async function answerWanda(allow) {
  const { to } = await ask('/wanda/answer', { allow });
  if (!opensWanda(to)) throw new Refused('broken');
  return to;
}
