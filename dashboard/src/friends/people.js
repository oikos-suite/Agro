import { useEffect, useSyncExternalStore } from 'react';
import { gql } from '../api.js';
import { kolbxyzConfig } from '../kolbxyz.js';
import { lookFrom, lookOf } from './look.js';

/**
 * Who each username on the page is: their name and how they are drawn, as they chose on their
 * kolbxyz account. Somebody without one (on a server with its own accounts) goes by their username,
 * which also decides their animal.
 */
const LOOKS = `query Looks($usernames: [String!]!) {
  looks(usernames: $usernames) { username name animal coat planet colour picture }
}`;

/** Not known yet: drawn as nobody, rather than as an animal that would change a moment later. */
const NOBODY = { name: '', account: '', look: null };
/** Coming back from the account's own page shows what was changed there, without a reload. */
const STALE_MS = 10_000;

const known = new Map();
const wanted = new Set();
const watchers = new Set();
let queue = [];
let askedAt = 0;
/** Where the kolbxyz accounts are, once the server has said it hands sign-in over to them. */
let service = '';

/** Names wanted in the same moment go out as one query. */
function want(username) {
  if (!username || wanted.has(username)) return;
  wanted.add(username);
  if (queue.length === 0) queueMicrotask(ask);
  queue.push(username);
}

async function ask() {
  const usernames = queue;
  queue = [];
  askedAt = Date.now();
  let people = new Map();
  try {
    // Asked once: a lost connection reads as "no kolbxyz here", and would rename everybody.
    if (!service) {
      const config = await kolbxyzConfig();
      if (config.enabled) service = config.account;
    }
    if (service) {
      const body = await (await gql(LOOKS, { usernames })).json();
      people = new Map((body?.data?.looks ?? []).map((person) => [person.username, person]));
    }
  } catch {
    // No answer, or signed out, which the page's own requests report. Whoever is known stays so.
    people = null;
  }
  for (const username of usernames) {
    const person = people?.get(username);
    if (person) known.set(username, { name: person.name, account: service, look: lookFrom(person) });
    else if (people || !known.has(username)) known.set(username, { name: username, account: '', look: lookOf(username) });
  }
  for (const watcher of watchers) watcher();
}

function refresh() {
  if (document.visibilityState !== 'visible' || Date.now() - askedAt < STALE_MS || queue.length > 0) return;
  queue = [...wanted];
  void ask();
}

function watch(watcher) {
  if (watchers.size === 0) document.addEventListener('visibilitychange', refresh);
  watchers.add(watcher);
  return () => {
    watchers.delete(watcher);
    if (watchers.size === 0) document.removeEventListener('visibilitychange', refresh);
  };
}

/**
 * `account` is the address of the kolbxyz account service when the person has an account there, and
 * empty otherwise. `look` is null until the person is known.
 */
export function usePerson(username) {
  const person = useSyncExternalStore(watch, () => known.get(username) ?? NOBODY);
  useEffect(() => want(username), [username]);
  return person;
}

/** For the tests: the next page starts knowing nobody. */
export function forgetPeople() {
  known.clear();
  wanted.clear();
  queue = [];
  askedAt = 0;
  service = '';
}
