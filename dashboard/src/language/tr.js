/**
 * The words on screen, in the person's language.
 *
 * The dashboard is written in English, and its English words are the keys: `tr('Sign out')` is
 * "Déconnexion" in French, and what has no translation stays in English. The words of each language
 * are in a folder beside this one. Whose language it is, and when it changes: `language.js`.
 */
import { Fragment, createElement } from 'react';
import { FRENCH } from './french/index.js';

export const LANGUAGES = { en: 'English', fr: 'Français' };
export const isLanguage = (it) => typeof it === 'string' && Object.hasOwn(LANGUAGES, it);

const BOOKS = { fr: FRENCH };
let spoken = 'en';

export const language = () => spoken;
export function setLanguage(it) {
  spoken = it;
}

const translated = (text) => (Object.hasOwn(BOOKS[spoken] ?? {}, text) ? BOOKS[spoken][text] : text);
const filled = (text, fill) => text.replace(/\{(\d)\}/g, (_, place) => String(fill[place] ?? ''));

/** `tr('Renamed to “{0}”.', name)`: the text, with what goes in its places. */
export const tr = (text, ...fill) => filled(translated(text), fill);

/**
 * `many(3, '{0} play', '{0} plays')`: the one that goes with a number, which is what fills `{0}`.
 * What English says the same way for one and for several may still have two forms in another
 * language: its book then gives `{ one, other }`.
 */
export function many(n, one, other, ...fill) {
  const form = new Intl.PluralRules(spoken).select(n) === 'one' ? 'one' : 'other';
  const text = translated(form === 'one' ? one : other);
  return filled(text[form] ?? text, [number(n), ...fill]);
}

/** A word of a table, written before the language is known: whoever shows it passes it to `tr`. */
export const said = (text) => text;

const MARKS = {
  b: (inside) => createElement('strong', null, ...inside),
  code: (inside) => createElement('code', null, ...inside)
};

/**
 * A sentence with something else than words in it: `rich('Shown <b>once</b>.')`. `how` adds other
 * marks, each making an element of what is between them, and `{0}` may be an element too.
 */
export function rich(text, how, ...fill) {
  const marks = { ...MARKS, ...how };
  const pieces = translated(text).split(/<(\w+)>(.*?)<\/\1>/s);
  const parts = (piece) => piece.split(/\{(\d)\}/).map((it, i) => (i % 2 ? fill[it] : it));
  const nodes = [];
  for (let i = 0; i < pieces.length; i += 3) {
    nodes.push(...parts(pieces[i]));
    if (i + 1 < pieces.length) nodes.push(marks[pieces[i + 1]](parts(pieces[i + 2])));
  }
  return nodes.map((node, i) => createElement(Fragment, { key: i }, node));
}

/** How dates and numbers are written: as this browser's owner does, when they read this language. */
export const locale = () => navigator.languages?.find((it) => it.split('-')[0] === spoken) ?? spoken;
export const number = (n, options) => n.toLocaleString(locale(), options);
export const day = (at, options) => new Date(at).toLocaleDateString(locale(), options);
export const moment = (at) => new Date(at).toLocaleString(locale());
