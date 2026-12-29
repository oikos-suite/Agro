import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import AccountSettingsTab from '../tabs/AccountSettingsTab.jsx';
import LinksTab from '../tabs/LinksTab.jsx';
import StatsTab from '../tabs/StatsTab.jsx';
import FriendRequests from '../tabs/social/FriendRequests.jsx';
import { answerDialog, stubDialogs } from '../test/dialogs.js';
import { installFakeServer } from '../test/fakeServer.js';
import { HOUSE, HOUSE_REST } from '../test/house.js';
import { setLanguage } from './tr.js';

/** What comes back from a press is said in the same language as the button. */
stubDialogs();
beforeEach(() => setLanguage('fr'));
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  setLanguage('en');
});

const serve = (graphql) => installFakeServer({ graphql: { ...HOUSE, ...graphql }, rest: HOUSE_REST });
const press = async (name, at = 0) => fireEvent.click((await screen.findAllByRole('button', { name }))[at]);
const type = (label, value) => fireEvent.change(screen.getByLabelText(label), { target: { value } });
/** Finds a sentence whatever kind of space its French punctuation takes. */
const says = (sentence) => screen.findByText((_, element) =>
  element.children.length === 0 && element.textContent.replace(/[\u00a0\u202f]/g, ' ').includes(sentence));

it('a request that is no longer there', async () => {
  const onChanged = vi.fn();
  serve({ acceptFriendRequest: true, removeFriend: false });
  render(<FriendRequests requests={HOUSE.friendRequests} onChanged={onChanged} />);
  await press('Accepter');
  await waitFor(() => expect(onChanged).toHaveBeenCalledOnce());
  await press('Refuser');
  expect(await says('Cette demande n’est plus ouverte.')).toBeTruthy();
  await press('Annuler');
  expect(onChanged).toHaveBeenCalledOnce();
});

it('a link that is only half gone, and one the server keeps', async () => {
  serve({ deleteLink: ({ id }) => (id === 'k3' ? { deleted: true, navidromeCleanupRequired: true } : { errors: [{ message: 'That code was not accepted' }] }) });
  render(<LinksTab username="kolb" />);
  const notice = () => document.querySelector('.backup-notice')?.textContent ?? '';
  await press('Supprimer le lien');
  await waitFor(() => expect(notice()).toContain('Retiré d’Agro.'));
  await press('Supprimer le lien');
  await waitFor(() => expect(notice()).toContain('Ce code n’a pas été accepté'));
});

it('two-factor sign-in, turned on, given new codes, and turned off', async () => {
  serve({
    beginTotp: { otpauthUri: 'otpauth://totp/Agro:kolb?secret=ABC', secretBase32: 'ABC' },
    confirmTotp: { recoveryCodes: ['one-two'], devicesSignedOut: 2 }, regenerateRecoveryCodes: ['three-four'], disableTotp: true
  });
  render(<AccountSettingsTab username="kolb" signIn={{ linkedTo: null }} />);
  const code = (placeholder) => fireEvent.change(screen.getByPlaceholderText(placeholder), { target: { value: '123456' } });
  await press('Activer');
  await screen.findByText('ABC');
  code('Code à 6 chiffres');
  await press('Vérifier et activer');
  expect(await says('2 autres appareils ont été déconnectés')).toBeTruthy();
  await press('Nouveaux codes de secours');
  code('Code du moment');
  await press('Nouveaux codes de secours');
  expect(await says('Voici de nouveaux codes de secours.')).toBeTruthy();
  await press('Désactiver');
  code('Code du moment');
  await press('Désactiver');
  await answerDialog('Désactiver');
  expect(await says('La double authentification est désactivée.')).toBeTruthy();
});

it('the statistics of another time, and of one device', async () => {
  const server = serve();
  render(<StatsTab username="kolb" nodes={HOUSE.activeNodes} />);
  await screen.findByText('812');
  type('Période', 'YEAR');
  type('Appareil', 'Salon');
  await waitFor(() => expect(server.calls.at(-1).variables).toEqual({ user: 'kolb', period: 'YEAR', device: 'Salon' }));
});
