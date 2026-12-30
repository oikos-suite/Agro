import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { forgetPeople } from '../../friends/people.js';
import { installFakeServer } from '../../test/fakeServer.js';
import { HOUSE, HOUSE_REST } from '../../test/house.js';
import SocialTab from '../SocialTab.jsx';

const home = (graphql, more) => {
  const server = installFakeServer({ graphql, rest: HOUSE_REST });
  render(<SocialTab username="kolb" handoff={null} nodes={[]} {...more} />);
  return server;
};
const comesBefore = (one, other) => !!(one.compareDocumentPosition(other) & Node.DOCUMENT_POSITION_FOLLOWING);

beforeEach(forgetPeople);
afterEach(() => {
  cleanup();
  delete Element.prototype.scrollIntoView;
});

describe('the sheet under the planet', () => {
  it('says what there is to say first, then who asks, then what everybody has been up to', async () => {
    home(HOUSE, { children: <p>Turn it on</p> });
    const said = [
      screen.getByText('Turn it on'), await screen.findByText('Odile'),
      ...['Activity', 'Circle'].map((name) => screen.getByRole('heading', { name })), screen.getByText('Taste match')
    ];
    for (let i = 1; i < said.length; i++) expect(comesBefore(said[i - 1], said[i])).toBe(true);
    expect(screen.queryByText(/No friends yet/)).toBeNull();
  });

  it('says how to find friends only once it knows there are none', async () => {
    home({ friends: [], circleRecap: null });
    expect(screen.queryByText(/No friends yet/)).toBeNull();
    expect(screen.getAllByText('Loading…')).toHaveLength(2);
    expect(await screen.findByText(/No friends yet/)).toBeTruthy();
    expect(screen.getByText('Nothing to recap yet.')).toBeTruthy();
    expect(screen.queryByText('Taste match')).toBeNull();
  });

  it('brings the form for a friend into sight, and gives the button back once it is closed', async () => {
    const seen = vi.fn();
    Element.prototype.scrollIntoView = function scrollIntoView() { seen(this); };
    home(HOUSE);
    const add = screen.getByRole('button', { name: 'Add friend' });
    fireEvent.click(add);
    const field = screen.getByLabelText('Username or friend code');
    expect(seen.mock.lastCall[0].contains(field)).toBe(true);
    expect(add.disabled).toBe(true);
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(add.disabled).toBe(false);
    await waitFor(() => expect(screen.getByText('Odile')).toBeTruthy());
  });

  it('asks again for the window and the period that are chosen', async () => {
    const server = home(HOUSE);
    await screen.findByText('Anthem of the month');
    fireEvent.change(screen.getByLabelText('Window'), { target: { value: '30' } });
    fireEvent.change(screen.getByLabelText('Period'), { target: { value: 'YEAR' } });
    await waitFor(() => expect(server.calls.at(-1).variables).toMatchObject({ days: 30, period: 'YEAR' }));
  });
});
