import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import AlbumEditor from './AlbumEditor.jsx';

const tags = (title, trackNo) => ({
  title, artist: 'Lumen Drift', album: 'Tidewater', albumArtist: null, trackNo, discNo: null, year: 2019, genre: null,
});
const LISTING = {
  path: 'in',
  folders: [],
  others: [],
  tracks: [
    { name: 'a.flac', path: 'in/a.flac', tags: tags('Low Tide', 1), durationMs: 221000, hasCover: false },
    { name: 'b.flac', path: 'in/b.flac', tags: tags('salt glass', 2), durationMs: 252000, hasCover: false },
  ],
};

/** The editor's routes, answered from `state`; every call is kept in `calls`. */
function server(state) {
  const calls = [];
  const json = (status, body) => new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
  globalThis.fetch = vi.fn(async (input, init = {}) => {
    const url = String(input);
    const method = init.method || 'GET';
    const path = url.split('?')[0];
    calls.push({ method, path, body: init.body, grant: init.headers?.['x-agro-edit-grant'] });
    if (path === '/api/v1/edit/status') {
      return json(200, { available: true, server: 'Navidrome', unlocked: state.unlocked, serverUser: state.unlocked ? 'k' : null });
    }
    if (path === '/api/v1/edit/unlock') {
      state.unlocked = true;
      return json(200, { grant: 'g-123', server: 'Navidrome', serverUser: 'k', idleMinutes: 30 });
    }
    if (path === '/api/v1/edit/locate') return json(200, { folders: ['in'] });
    if (path === '/api/v1/edit/folder') return json(200, LISTING);
    if (path === '/api/v1/edit/preview') {
      return json(200, { changes: [{ kind: 'tags', path: 'in/b.flac', before: tags('salt glass', 2), after: tags('Salt Glass', 2) }] });
    }
    if (path === '/api/v1/edit/batches' && method === 'POST') return json(202, { batchId: '0b5c3f1e-7a2d-4c1b-9e8f-1a2b3c4d5e6f' });
    if (path === '/api/v1/edit/batches') return json(200, [{ id: '0b5c3f1e-7a2d-4c1b-9e8f-1a2b3c4d5e6f', state: 'applied', undoable: true }]);
    if (path === '/api/v1/edit/batches/0b5c3f1e-7a2d-4c1b-9e8f-1a2b3c4d5e6f') {
      return json(200, [{ change: { kind: 'tags', path: 'in/b.flac', before: {}, after: {} }, done: true }]);
    }
    return json(404, { error: 'not found' });
  });
  return calls;
}

beforeEach(() => {
  localStorage.setItem('agro.token', 'test-token-0123456789abcdef');
  sessionStorage.clear();
});
afterEach(cleanup);

describe('the album editor', () => {
  it('asks for the music server first, and keeps the grant for this tab only', async () => {
    const calls = server({ unlocked: false });
    render(<AlbumEditor albumId={'Lumen Drift\u0001Tidewater'} onClose={() => {}} onApplied={() => {}} />);
    fireEvent.change(await screen.findByLabelText('Navidrome username'), { target: { value: 'k' } });
    fireEvent.change(screen.getByLabelText('Password'), { target: { value: 'secret' } });
    fireEvent.click(screen.getByRole('button', { name: /Unlock editing/ }));
    expect(await screen.findByLabelText('Album title')).toBeTruthy();
    expect(sessionStorage.getItem('agro.editGrant')).toBe('g-123');
    expect(calls.find((c) => c.path === '/api/v1/edit/folder').grant).toBe('g-123');
    expect(JSON.parse(calls.find((c) => c.path === '/api/v1/edit/unlock').body)).toEqual({ username: 'k', password: 'secret' });
  });

  it('turns an edit into a reviewed, applied batch', async () => {
    sessionStorage.setItem('agro.editGrant', 'g-123');
    const calls = server({ unlocked: true });
    const applied = vi.fn();
    render(<AlbumEditor albumId={'Lumen Drift\u0001Tidewater'} onClose={() => {}} onApplied={applied} />);
    const titles = await screen.findAllByLabelText('Title');
    fireEvent.change(titles[1], { target: { value: 'Salt Glass' } });
    expect(screen.getByText(/Was title “salt glass”/)).toBeTruthy();
    expect(screen.getByText('1 change')).toBeTruthy();

    fireEvent.click(screen.getByRole('button', { name: /Review/ }));
    expect(await screen.findByText('in/b.flac')).toBeTruthy();
    const preview = calls.find((c) => c.path === '/api/v1/edit/preview');
    expect(JSON.parse(preview.body).files).toEqual([{ path: 'in/b.flac', tags: { title: 'Salt Glass' } }]);

    fireEvent.click(screen.getByRole('button', { name: /Apply 1 change/ }));
    fireEvent.click(await screen.findByRole('button', { name: /Back to the album/ }));
    expect(applied).toHaveBeenCalledWith('Lumen Drift\u0001Tidewater');
    await waitFor(() => expect(calls.some((c) => c.path === '/api/v1/edit/batches' && c.method === 'POST')).toBe(true));
  });

  it('takes the last change back, and refuses a year that is not one', async () => {
    sessionStorage.setItem('agro.editGrant', 'g-123');
    server({ unlocked: true });
    render(<AlbumEditor albumId={'Lumen Drift\u0001Tidewater'} onClose={() => {}} onApplied={() => {}} />);
    const year = await screen.findByLabelText('Year');
    fireEvent.change(year, { target: { value: 'soon' } });
    fireEvent.click(screen.getByRole('button', { name: /Review/ }));
    expect(screen.getByRole('alert').textContent).toMatch(/year/);
    fireEvent.click(screen.getByRole('button', { name: 'Undo the last change' }));
    expect(screen.getByLabelText('Year').value).toBe('2019');
  });
});
