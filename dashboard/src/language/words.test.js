import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseSync } from 'vite';
import { describe, expect, it } from 'vitest';
import { FRENCH, SUBJECTS } from './french/index.js';

const under = (folder, kind) =>
  readdirSync(folder, { recursive: true }).filter((file) => kind.test(file)).map((file) => join(folder, file));

const SOURCES = under('src', /(?<!\.test)\.jsx?$/).filter((file) => !file.includes('src/language/'));
/** Which arguments of each function are words to say. */
const SAYS = { tr: [0], rich: [0], said: [0], many: [1, 2] };
/** Names, which are the same in every language. */
const NAMES = ['Agro', 'GitHub', 'z'];

const said = new Set();
const bare = [];

/** Every text an expression may come to: `error || 'It failed'`, `one ? 'this' : 'that'`. */
function texts(node) {
  if (node.type === 'Literal') return typeof node.value === 'string' ? [node.value] : [];
  if (node.type === 'LogicalExpression') return [...texts(node.left), ...texts(node.right)];
  if (node.type === 'ConditionalExpression') return [...texts(node.consequent), ...texts(node.alternate)];
  return [];
}

function read(node, file) {
  if (Array.isArray(node)) node.forEach((one) => read(one, file));
  if (!node || typeof node.type !== 'string') return;
  if (node.type === 'CallExpression' && Object.hasOwn(SAYS, node.callee.name ?? '')) {
    SAYS[node.callee.name].forEach((at) => texts(node.arguments[at]).forEach((text) => said.add(text)));
  }
  const shown = node.type === 'JSXText'
    || (node.type === 'JSXAttribute' && /^(title|aria-label|alt|label|hint)$/.test(node.name.name) && node.value);
  const words = node.type === 'JSXText' ? node.value : node.value?.value;
  if (shown && typeof words === 'string' && /\p{L}/u.test(words) && !NAMES.includes(words.trim())) {
    bare.push(`${file}: ${words.trim()}`);
  }
  Object.values(node).forEach((inside) => inside && typeof inside === 'object' && read(inside, file));
}
for (const file of SOURCES) read(parseSync(file, readFileSync(file, 'utf8')).program, file);

const forms = (french) => (typeof french === 'string' ? [french] : [french.one, french.other]);
const marksOf = (text) => (text.match(/\{\d\}|<\/?\w+>/g) ?? []).sort().join(' ');

describe('the words on screen', () => {
  it('all go through the dictionary', () => {
    expect(said.size).toBeGreaterThan(500);
    expect(bare).toEqual([]);
  });

  it('all have their French', () => {
    expect([...said].filter((text) => !Object.hasOwn(FRENCH, text))).toEqual([]);
  });

  it('are still said, once translated', () => {
    const { TOLD, ...ours } = SUBJECTS;
    expect(Object.keys(Object.assign({}, ...Object.values(ours))).filter((text) => !said.has(text))).toEqual([]);
    const server = under('../src', /\.rs$/).map((file) => readFileSync(file, 'utf8')).join('\n');
    expect(Object.keys(TOLD).filter((text) => !server.includes(`"${text}"`))).toEqual([]);
  });

  it('are translated in one place each', () => {
    const all = Object.values(SUBJECTS).flatMap(Object.keys);
    expect(all.filter((text, i) => all.indexOf(text) !== i)).toEqual([]);
  });

  it('keep what goes inside them', () => {
    const wrong = Object.entries(FRENCH).filter(([text, french]) =>
      forms(french).some((form) => marksOf(form) !== marksOf(text)));
    expect(wrong).toEqual([]);
  });

  it('are written as French is', () => {
    // A curly apostrophe, and a space that does not break before a double sign and inside quotes.
    const wrong = Object.values(FRENCH).flatMap(forms)
      .filter((form) => /'|\.\.\.|[^\u00a0][?!;»]|[^\u00a0\d/]:(?!\/\/)|«[^\u00a0]/u.test(form.replace(/https?:\/\//g, '')));
    expect(wrong).toEqual([]);
  });
});
