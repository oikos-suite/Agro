/** The routes of "Tidy up" (see `src/edit/tidy.rs` on the server), behind the editor's grant. */
import { call, query } from '../editApi.js';

/** How many problems the server sends at once. A shorter page is the last. */
export const PAGE = 50;

export const tidyStatus = () => call('/api/v1/edit/tidy');
export const startCheck = () => call('/api/v1/edit/tidy/check', { method: 'POST' });
export const cancelCheck = () => call('/api/v1/edit/tidy/cancel', { method: 'POST' });
export const listFindings = async (kind, offset) =>
  (await call(`/api/v1/edit/tidy/findings?${query({ kind, offset })}`)).findings;
export const askFixes = (accepted) => call('/api/v1/edit/tidy/fixes', { method: 'POST', json: accepted });
