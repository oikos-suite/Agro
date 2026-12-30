/**
 * The metadata editor's REST routes (see `src/edit.rs` on the server).
 *
 * Two credentials travel with every call: the Agro token, which says who is signed in here, and an
 * edit grant, which says that person proved they administer the music server. The grant lives in
 * sessionStorage, so it ends with the tab, as the unlock card promises.
 */
import { getToken } from '../api.js';
import { tr } from '../language/tr.js';

const GRANT_KEY = 'agro.editGrant';

export const grant = {
  get: () => sessionStorage.getItem(GRANT_KEY) || '',
  set: (value) => sessionStorage.setItem(GRANT_KEY, value),
  clear: () => sessionStorage.removeItem(GRANT_KEY),
};

/** A refusal from the editor: `code` is stable (`EDIT_LOCKED`, `EDIT_BUSY`…), `message` is for people. */
export class EditError extends Error {
  constructor(status, code, message) {
    super(tr(message || 'HTTP {0}', status));
    this.name = 'EditError';
    this.status = status;
    this.code = code || '';
    this.unauthorized = status === 401 && !code;
    this.locked = code === 'EDIT_LOCKED';
  }
}

export async function call(path, { method = 'GET', json, body, contentType } = {}) {
  const headers = { Authorization: `Bearer ${getToken()}` };
  const held = grant.get();
  if (held) headers['x-agro-edit-grant'] = held;
  if (json !== undefined) headers['Content-Type'] = 'application/json';
  if (contentType) headers['Content-Type'] = contentType;
  const res = await fetch(path, {
    method,
    headers,
    body: json !== undefined ? JSON.stringify(json) : body,
  });
  if (res.status === 204) return null;
  const text = await res.text();
  let parsed = null;
  try {
    parsed = text ? JSON.parse(text) : null;
  } catch {
    parsed = null;
  }
  if (!res.ok) {
    const error = new EditError(res.status, parsed?.code, parsed?.error);
    if (error.locked) grant.clear();
    throw error;
  }
  return parsed;
}

export const query = (params) => new URLSearchParams(params).toString();

export const editStatus = () => call('/api/v1/edit/status');

export async function unlock(username, password) {
  const unlocked = await call('/api/v1/edit/unlock', { method: 'POST', json: { username, password } });
  grant.set(unlocked.grant);
  return unlocked;
}

export async function lock() {
  await call('/api/v1/edit/lock', { method: 'POST' });
  grant.clear();
}

export const listFolder = (path) => call(`/api/v1/edit/folder?${query({ path })}`);
export const locateAlbum = (albumId) => call(`/api/v1/edit/locate?${query({ album: albumId })}`);
export const previewBatch = (request) => call('/api/v1/edit/preview', { method: 'POST', json: request });
export const applyBatch = (request) => call('/api/v1/edit/batches', { method: 'POST', json: request });
export const listBatches = () => call('/api/v1/edit/batches');

/** Batch ids are UUIDs the server made; anything else is refused before it can reach a URL. */
const BATCH_ID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

function batchPath(id) {
  if (typeof id !== 'string' || !BATCH_ID.test(id)) {
    throw new EditError(0, 'EDIT_BAD_BATCH', tr('The server sent a batch id that is not a UUID.'));
  }
  return `/api/v1/edit/batches/${id}`;
}

export const batchChanges = async (id) => call(batchPath(id));
export const undoBatch = async (id) => call(`${batchPath(id)}/undo`, { method: 'POST' });

export const putCover = (folder, file) =>
  call(`/api/v1/edit/cover?${query({ folder })}`, { method: 'PUT', body: file, contentType: file.type });
