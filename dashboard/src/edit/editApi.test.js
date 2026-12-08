import { afterEach, describe, expect, it, vi } from 'vitest';
import { batchChanges, undoBatch } from './editApi.js';

afterEach(() => vi.unstubAllGlobals());

describe('the editor API', () => {
  it('refuses a batch id that is not a UUID before calling anything', async () => {
    const fetchSpy = vi.fn();
    vi.stubGlobal('fetch', fetchSpy);
    await expect(batchChanges('../../admin')).rejects.toMatchObject({ code: 'EDIT_BAD_BATCH' });
    await expect(undoBatch(42)).rejects.toMatchObject({ code: 'EDIT_BAD_BATCH' });
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('puts a UUID batch id in the path as it is', async () => {
    const fetchSpy = vi.fn(async () => new Response('[]', { status: 200 }));
    vi.stubGlobal('fetch', fetchSpy);
    await batchChanges('0b5c3f1e-7a2d-4c1b-9e8f-1a2b3c4d5e6f');
    expect(fetchSpy.mock.calls[0][0]).toBe('/api/v1/edit/batches/0b5c3f1e-7a2d-4c1b-9e8f-1a2b3c4d5e6f');
  });
});
