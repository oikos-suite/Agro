/**
 * Which language the dashboard is in, and what changes it.
 *
 * Somebody signed in with a kolbxyz account reads the language of that account, the same in every
 * service: what they choose here is told to it, and what they choose elsewhere is heard here with
 * the next poll. Everybody else reads what they chose in this browser, or what it asks for.
 */
import { useSyncExternalStore } from 'react';
import { getToken, gql } from '../api.js';
import { isLanguage, language, setLanguage } from './tr.js';

const KEPT = 'agro.language';
/** What was chosen before signing in, for an account that has no language yet. */
const WAITING = 'agro.language.waits';

const CHOOSE = `mutation Choose($language: String!) { chooseLanguage(language: $language) }`;

const listeners = new Set();
/** How many choices the server has been told of, and whether it is being told of one now. */
let told = 0;
let telling = false;
/** The session whose account has been offered what waited for one. */
let offered = '';

// Storage can be blocked (private windows, strict settings): the choice then lasts as the page does.
function read(key) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}
function write(key, value) {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {
    // Not kept, and nothing to do about it.
  }
}

function speak(next) {
  write(KEPT, next);
  if (next === language()) return;
  setLanguage(next);
  document.documentElement.lang = next;
  listeners.forEach((heard) => heard());
}

/** What the browser asks for first among the languages there are, or English. */
const wished = () => (navigator.languages ?? []).map((it) => it.split('-')[0]).find(isLanguage) ?? 'en';

// Before anything is drawn, or even said: whoever comes back from signing in finds words already
// waiting for them.
const kept = read(KEPT);
setLanguage(isLanguage(kept) ? kept : wished());
document.documentElement.lang = language();

function subscribe(heard) {
  listeners.add(heard);
  return () => listeners.delete(heard);
}
/** The language on screen. A component that calls it is drawn again when that changes. */
export const useLanguage = () => useSyncExternalStore(subscribe, language);

/**
 * Speaks `next` at once and tells the account. When the account cannot be told, the page goes back
 * to what it was in, and this rejects with the server's own words: nothing may look chosen that is
 * not.
 */
export async function choose(next) {
  const before = language();
  speak(next);
  if (!getToken()) {
    write(WAITING, next);
    return;
  }
  telling = true;
  try {
    const body = await (await gql(CHOOSE, { language: next })).json();
    if (body?.errors?.length) throw new Error(body.errors[0].message);
    write(WAITING, null);
  } catch (failure) {
    if (language() === next) speak(before);
    throw failure;
  } finally {
    telling = false;
    told += 1;
  }
}

/** Taken before asking the server for the language, and given to `follow` with its answer. */
export const beforeAsking = () => told;

/** The account's language, as the server knows it: null when none was chosen, or no account. */
export async function follow(theirs, askedAt) {
  // The answer to a question older than the last choice made here is not news.
  if (telling || askedAt !== told) return;
  const waiting = read(WAITING);
  if (isLanguage(theirs)) {
    write(WAITING, null);
    speak(theirs);
  } else if (!theirs && isLanguage(waiting) && offered !== getToken()) {
    // Once: a server that cannot take it now is not asked again until the next visit.
    offered = getToken();
    await choose(waiting);
  }
}
