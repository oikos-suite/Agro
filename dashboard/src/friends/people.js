import { useEffect, useSyncExternalStore } from 'react';
import { gql } from '../api.js';
import { lookFrom, lookOf } from './look.js';

/**
 * Who each username on the page is: their name and how they are drawn, as they chose on their
 * kolbxyz account. Somebody without one (on a server with its own accounts) goes by their username,
 * which also decides their animal.
 */
const LOOK = 'username name animal coat planet colour picture';
const LOOKS = `query Looks($usernames: [String!]!) { looks(usernames: $usernames) { ${LOOK} } }`;
/** Whoever is signed in and the people around them, before any of their names is known here. */
const CIRCLE = `query Circle { kolbxyzSignIn { enabled account } looks { ${LOOK} } }`;

/** Not known yet: drawn as nobody, rather than as an animal that would change a moment later. */
const NOBODY = { name: '', account: '', look: null };
/** Coming back from the account's own page shows what was changed there, without a reload. */
const STALE_MS = 10_000;

const known = new Map();
const wanted = new Set();
const watchers = new Set();
let queue = [];
let askedAt = 0;
/** The answer about the circle, or the wait for it: null once it could not be had. */
let circle = null;

/** Names wanted in the same moment go out as one query. */
function want(username) {
  if (!username || wanted.has(username)) return;
  wanted.add(username);
  if (queue.length === 0) queueMicrotask(ask);
  queue.push(username);
}

async function answer(query, variables) {
  const body = await (await gql(query, variables)).json();
  if (!body?.data) throw new Error('No answer about people');
  return body.data;
}

/** `account` is where the kolbxyz accounts are, on a server that hands sign-in over to them. */
async function askCircle() {
  askedAt = Date.now();
  const { kolbxyzSignIn, looks } = await answer(CIRCLE);
  return { account: kolbxyzSignIn?.enabled ? kolbxyzSignIn.account : '', looks: looks ?? [] };
}

/** Asks who is around, unless that is known or being asked. */
export function meetCircle() {
  circle ??= askCircle().catch(() => {
    // Signed out or cut off, which the page's own requests report. The next name asks again.
    circle = null;
    return null;
  });
  return circle;
}

/** What the server says of these people, or nothing at all when it could not be asked. */
async function peopleNamed(usernames) {
  const met = await meetCircle();
  if (!met) return null;
  const people = new Map(met.looks.map((person) => [person.username, person]));
  const others = met.account ? usernames.filter((username) => !people.has(username)) : [];
  if (others.length > 0) {
    const { looks } = await answer(LOOKS, { usernames: others });
    for (const person of looks) people.set(person.username, person);
  }
  return { account: met.account, people };
}

async function ask() {
  const usernames = queue;
  queue = [];
  const said = await peopleNamed(usernames).catch(() => null);
  for (const username of usernames) {
    const person = said?.people.get(username);
    if (person) known.set(username, { name: person.name, account: said.account, look: lookFrom(person) });
    // Whoever is known stays so when nothing was said: a lost connection renames nobody.
    else if (said || !known.has(username)) known.set(username, { name: username, account: '', look: lookOf(username) });
  }
  for (const watcher of watchers) watcher();
}

function refresh() {
  if (document.visibilityState !== 'visible' || Date.now() - askedAt < STALE_MS || queue.length > 0) return;
  circle = null;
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

/** Whoever signs in next starts knowing nobody. */
export function forgetPeople() {
  known.clear();
  wanted.clear();
  queue = [];
  askedAt = 0;
  circle = null;
}
