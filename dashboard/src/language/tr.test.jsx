import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/react';
import { formatBytes } from '../api.js';
import { formatDate } from '../components/library/format.js';
import { formatHours, monthNames } from '../tabs/stats/format.js';
import { ago } from '../tabs/vault/sections.js';
import { many, number, rich, setLanguage, tr } from './tr.js';

beforeEach(() => setLanguage('fr'));
afterEach(() => {
  setLanguage('en');
  cleanup();
});
const plain = (text) => text.replace(/[\u00a0\u202f]/g, ' ');

describe('saying something in French', () => {
  it('fills the places, and leaves in English what has no French', () => {
    expect(plain(tr('Renamed to “{0}”.', 'Salon'))).toBe('Renommé en « Salon ».');
    expect(tr('Something the server made up')).toBe('Something the server made up');
    expect(tr('constructor')).toBe('constructor');
  });

  it('counts as French does: none is singular', () => {
    expect(plain(many(0, '{0} play', '{0} plays'))).toBe('0 écoute');
    expect(plain(many(1200, '{0} play', '{0} plays'))).toBe('1 200 écoutes');
    // English says these the same way, French does not.
    expect(plain(many(1, '{0} day streak', '{0} day streak'))).toBe('Série de 1 jour');
    expect(plain(many(3, '{0} day streak', '{0} day streak'))).toBe('Série de 3 jours');
    expect(plain(many(1_000_000, '{0} play', '{0} plays'))).toBe('1 000 000 écoutes');
  });

  it('writes numbers, sizes, dates and lengths the French way', () => {
    expect(number(3.5)).toBe('3,5');
    expect(plain(formatBytes(1.5 * 1024 ** 3))).toBe('1,5 Go');
    expect(plain(formatHours(3900))).toBe('1 h 5 min');
    expect(formatDate('2026-03-09T12:00:00Z')).toBe('9 mars 2026');
    expect(monthNames('long')[7]).toBe('août');
    expect(plain(ago(new Date(Date.now() - 2 * 3600_000).toISOString()))).toBe('il y a 2 heures');
    expect(plain(ago(new Date(Date.now() - 3 * 86400_000).toISOString()))).toBe('il y a 3 jours');
    expect(plain(ago(new Date(Date.now() - 60_000).toISOString()))).toBe('il y a 1 minute');
  });

  it('puts elements inside a sentence, wherever the words place them', () => {
    const { container } = render(
      <p>{rich('Not here yet? <a>Send them a friend link</a> from your kolbxyz account.', { a: (inside) => <a href="/x">{inside}</a> })}</p>
    );
    expect(container.querySelector('a').textContent).toBe('Envoyez un lien d’ami');
    expect(plain(container.textContent)).toBe('Pas encore ici ? Envoyez un lien d’ami depuis votre compte kolbxyz.');
  });
});
