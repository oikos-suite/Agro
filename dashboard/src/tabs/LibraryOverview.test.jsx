import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { installFakeServer } from '../test/fakeServer.js';
import LibraryOverview from './LibraryOverview.jsx';

const show = (available, isAdmin) => {
  const { fetched } = installFakeServer({
    graphql: { myPlaylists: [], followedPlaylists: [], myAlbums: [] },
    rest: { '/api/v1/edit/status': { body: { available, server: null, unlocked: false, serverUser: null } } }
  });
  const onTidyUp = vi.fn();
  render(<LibraryOverview username="kolb" isAdmin={isAdmin} onTidyUp={onTidyUp} />);
  return { fetched, onTidyUp };
};

afterEach(cleanup);

describe('the way to “Tidy up”', () => {
  it('is there when the music folder can be edited', async () => {
    const { onTidyUp } = show(true, false);
    fireEvent.click(await screen.findByRole('button', { name: 'Tidy up' }));
    expect(onTidyUp).toHaveBeenCalled();
  });

  it('is there for an administrator without a folder, who can set one', () => {
    show(false, true);
    expect(screen.getByRole('button', { name: 'Tidy up' })).toBeTruthy();
  });

  it('is not there for someone who can do nothing about it', async () => {
    const { fetched } = show(false, false);
    await waitFor(() => expect(fetched('/api/v1/edit/status')).toBe(true));
    expect(screen.queryByRole('button', { name: 'Tidy up' })).toBe(null);
  });
});
