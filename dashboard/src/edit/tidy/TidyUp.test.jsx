import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { installFakeServer } from '../../test/fakeServer.js';
import TidyUp from './TidyUp.jsx';

const BATCH = '0b5c3f1e-7a2d-4c1b-9e8f-1a2b3c4d5e6f';
const finding = (id, kind, more) => ({
  id, kind, folder: `Marlow Quay/${id}`, title: '', album: id, albumArtist: 'Marlow Quay', files: 1, songs: 9,
  examples: [{ path: `Marlow Quay/${id}/01 - Ebb.flac`, trackNo: null }], spellings: [], copies: [],
  coverPx: null, error: null, coverKey: null, fix: null, ...more
});
const YEARS = ['Tidal', 'Flood'].map((id) => finding(id, 'missingYear', { fix: { year: 2018 } }));
const COVER = finding('Bare', 'missingCover');
const LAST = { finishedAt: 1798000000, files: 212, writable: true };
const IDLE = { phase: 'idle', done: 0, total: 0, folder: '', cancelled: false, error: null, last: null, kinds: [] };
const FOUND = {
  ...IDLE, last: LAST,
  kinds: [{ kind: 'missingYear', count: 2, fixable: 2 }, { kind: 'missingCover', count: 1, fixable: 0 }]
};
const REQUEST = { files: YEARS.map(({ folder }) => ({ path: `${folder}/01 - Ebb.flac`, tags: { year: 2018 }, seen: {} })) };

/** A server where a check is `tidy`, and whatever a test has to say otherwise. */
function serve(tidy, rest = {}) {
  sessionStorage.setItem('agro.editGrant', 'g-123');
  const state = { tidy, batch: 'applied' };
  const server = installFakeServer({
    rest: {
      '/api/v1/edit/status': { body: { available: true, server: 'Navidrome', unlocked: true, serverUser: 'k' } },
      '/api/v1/edit/tidy': () => ({ body: state.tidy }),
      '/api/v1/edit/tidy/fixes': { body: { requests: [REQUEST], changed: [] } },
      '/api/v1/edit/preview': (request) => ({
        body: { changes: request.files.map(({ path }) => ({ kind: 'tags', path, before: { year: null }, after: { year: 2018 } })) }
      }),
      '/api/v1/edit/batches': (request) => (request.files
        ? { status: 202, body: { batchId: BATCH } }
        : { body: [{ id: BATCH, state: state.batch, undoable: true }] }),
      [`/api/v1/edit/batches/${BATCH}`]: { body: [{ change: { kind: 'tags' }, done: true }] },
      [`/api/v1/edit/batches/${BATCH}/undo`]: () => {
        state.batch = 'undone';
        return { status: 202, body: {} };
      },
      ...rest
    }
  });
  // The kind a page is asked of is in its address, which the fake server leaves out of the answer.
  const answer = globalThis.fetch;
  globalThis.fetch = vi.fn(async (input, init) => {
    const url = new URL(String(input), 'http://agro');
    if (url.pathname !== '/api/v1/edit/tidy/findings') return answer(input, init);
    const findings = [...YEARS, COVER].filter(({ kind }) => kind === url.searchParams.get('kind'));
    return new Response(JSON.stringify({ findings: findings.slice(Number(url.searchParams.get('offset'))) }), { status: 200 });
  });
  const sent = (path) => server.calls.filter((call) => call.url === path).map((call) => call.variables);
  return { ...server, state, sent };
}

const open = () => render(<TidyUp username="kolb" onBack={() => {}} />);
const button = (name) => screen.getByRole('button', { name });
const press = async (name) => fireEvent.click(await screen.findByRole('button', { name }));

beforeEach(() => sessionStorage.clear());
afterEach(cleanup);

describe('tidying up', () => {
  it('asks for the music server before it shows anything', async () => {
    const { fetched } = serve(FOUND, {
      '/api/v1/edit/status': { body: { available: true, server: 'Navidrome', unlocked: false, serverUser: null } }
    });
    open();
    expect(await screen.findByLabelText('Navidrome username')).toBeTruthy();
    expect(fetched('/api/v1/edit/tidy')).toBe(false);
  });

  it('checks when asked, says how far it is, and can be stopped', async () => {
    const reading = { ...IDLE, phase: 'reading', done: 3000, total: 12000, folder: 'Marlow Quay/Tidal' };
    const { state, fetched } = serve(IDLE, {
      '/api/v1/edit/tidy/check': () => {
        state.tidy = reading;
        return { status: 202, body: reading };
      },
      '/api/v1/edit/tidy/cancel': () => {
        state.tidy = { ...IDLE, cancelled: true };
        return { body: {} };
      }
    });
    open();
    await press('Check my library');
    expect(await screen.findByText('3,000 of 12,000 songs')).toBeTruthy();
    expect(screen.getByText('Marlow Quay/Tidal')).toBeTruthy();
    expect(screen.getByRole('progressbar').getAttribute('aria-valuenow')).toBe('25');
    fireEvent.click(button('Stop'));
    expect(await screen.findByRole('button', { name: 'Check my library' }, { timeout: 3000 })).toBeTruthy();
    expect(fetched('/api/v1/edit/tidy/cancel')).toBe(true);
  });

  it('goes through the problems, and sends only what was accepted to the review', async () => {
    const { sent } = serve(FOUND);
    open();
    await press('Accept');
    expect(screen.getByRole('heading', { name: 'Give “Flood” its year' })).toBeTruthy();
    expect(button('Review 1').disabled).toBe(false);
    fireEvent.click(button('Skip'));
    expect(await screen.findByRole('heading', { name: 'Give “Bare” a cover' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Accept' })).toBe(null);
    expect(button('Open the album')).toBeTruthy();
    fireEvent.click(button('Skip'));
    expect(await screen.findByRole('heading', { name: 'All caught up' })).toBeTruthy();
    fireEvent.click(button('Review 1'));
    await screen.findByRole('button', { name: /^Apply/ });
    expect(sent('/api/v1/edit/tidy/fixes')).toEqual([{ ids: ['Tidal'], kinds: [], except: ['Flood', 'Bare'] }]);
  });

  it('accepts all of a kind, shows every change, writes it, and undoes it', async () => {
    const { sent, state } = serve(FOUND);
    open();
    await press('All 2 like this');
    fireEvent.click(button('Review 2'));
    const apply = await screen.findByRole('button', { name: 'Apply 2 changes' });
    expect(sent('/api/v1/edit/tidy/fixes')).toEqual([{ ids: [], kinds: ['missingYear'], except: [] }]);
    const row = screen.getByText('Marlow Quay/Flood/01 - Ebb.flac').closest('tbody');
    expect(within(row).getByText('2018')).toBeTruthy();
    expect(sent('/api/v1/edit/batches')).toEqual([]);

    fireEvent.click(apply);
    fireEvent.click(await screen.findByRole('button', { name: 'Undo this batch' }));
    // What goes to be written is what the server suggested, with what it saw in each file.
    expect(sent('/api/v1/edit/batches')[0]).toEqual({ ...REQUEST, label: 'Tidy up' });
    await waitFor(() => expect(button('Undone')).toBeTruthy());
    expect(state.batch).toBe('undone');
    fireEvent.click(button('Back to tidying up'));
    expect(await screen.findByRole('heading', { name: 'Give “Tidal” its year' })).toBeTruthy();
    expect(button('Review 0').disabled).toBe(true);
  });

  it('takes a choice back', async () => {
    serve(FOUND);
    open();
    await press('Accept');
    fireEvent.click(button('Take back the last choice'));
    expect(screen.getByRole('heading', { name: 'Give “Tidal” its year' })).toBeTruthy();
    expect(button('Review 0').disabled).toBe(true);
  });

  it('keeps the keyboard in the queue when a button goes away with its problem', async () => {
    serve(FOUND);
    open();
    const all = await screen.findByRole('button', { name: 'All 2 like this' });
    all.focus();
    fireEvent.click(all);
    await screen.findByRole('heading', { name: 'Give “Bare” a cover' });
    expect(document.activeElement).toBe(button('Skip'));
    fireEvent.click(document.activeElement);
    await screen.findByRole('heading', { name: 'All caught up' });
    expect(document.activeElement.textContent).toContain('All caught up');
  });

  it('names the files that changed since the check, and leaves them out', async () => {
    serve(FOUND, { '/api/v1/edit/tidy/fixes': { body: { requests: [], changed: ['Marlow Quay/Tidal/01 - Ebb.flac'] } } });
    open();
    await press('Accept');
    fireEvent.click(button('Review 1'));
    expect((await screen.findByRole('note')).textContent).toMatch(/^1 file changed since the check.*01 - Ebb\.flac$/);
    expect(screen.queryByRole('button', { name: /^Apply/ })).toBe(null);
  });

  it('only shows the problems of a folder it may not write to, and says why', async () => {
    serve({ ...FOUND, last: { ...LAST, writable: false } });
    open();
    expect(await screen.findByText(/can read the music folder but not write to it/)).toBeTruthy();
    expect(await screen.findByRole('heading', { name: 'Give “Tidal” its year' })).toBeTruthy();
    for (const name of ['Accept', 'Edit', 'All 2 like this', /^Review/]) expect(screen.queryByRole('button', { name })).toBe(null);
  });

  it.each([
    ['nothing to tidy', { ...IDLE, last: LAST }, 'Everything is in its place'],
    ['no music at all', { ...IDLE, last: { ...LAST, files: 0 } }, 'There is no music in the folder']
  ])('says so when there is %s', async (_, tidy, title) => {
    serve(tidy);
    open();
    expect(await screen.findByRole('heading', { name: title })).toBeTruthy();
    expect(button('Check again')).toBeTruthy();
  });

  it('says why a check stopped, above the list it had', async () => {
    serve({ ...FOUND, error: 'the library folder is not there' });
    open();
    expect((await screen.findByRole('alert')).textContent).toMatch(/the library folder is not there/);
    expect(await screen.findByRole('heading', { name: 'Give “Tidal” its year' })).toBeTruthy();
  });

  it('names the settings that are missing when there is no library', async () => {
    serve(IDLE, { '/api/v1/edit/status': { body: { available: false, server: null, unlocked: false, serverUser: null } } });
    open();
    expect(await screen.findByText('AGRO_LIBRARY_ROOT')).toBeTruthy();
    expect(screen.getByText('AGRO_SUBSONIC_URL')).toBeTruthy();
  });
});
