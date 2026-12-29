/**
 * The five steps the Apply card shows, read from the journal of the batches being applied.
 *
 * A batch runs moves, a rescan, tag and cover writes, a rescan (see `run.rs`). The journal marks
 * each change done as it happens, so the steps follow what has really happened on disk; the only
 * thing it cannot see is a rescan, which is "now" between the writes on either side of it.
 */
import { many, said, tr } from '../language/tr.js';

export const STEPS = [
  [said('Journal'), said('What each file looks like now')],
  [said('Move files'), said('Renames, before anything else')],
  [said('Rescan'), said('Plays and stars follow the moves')],
  [said('Write tags and covers'), said('In place, file by file')],
  [said('Rescan'), said('Your players see it')],
];

/**
 * Which step is current: 0–4, or 5 once everything is done.
 *
 * `runs` is one entry per batch, in the order they run: `{ state, changes: [{ change, done }] }`,
 * or `null` for a batch not started yet.
 */
export function currentStep(runs) {
  const started = runs.filter(Boolean);
  if (started.length === 0) return 0;
  const all = started.flatMap((r) => r.changes);
  const moves = all.filter((c) => c.change.kind === 'move');
  const writes = all.filter((c) => c.change.kind !== 'move');
  const finished = runs.every((r) => r && r.state === 'applied');
  if (finished) return 5;
  if (moves.some((c) => !c.done)) return 1;
  const pendingWrites = runs.some((r) => !r) || writes.some((c) => !c.done);
  if (!pendingWrites) return 4;
  return moves.length > 0 && !writes.some((c) => c.done) ? 2 : 3;
}

/** The batch that stopped, and why, if one did. */
export function failure(runs) {
  const failed = runs.find((r) => r && r.state === 'failed');
  return failed ? tr(failed.note || 'The batch stopped.') : '';
}

/** How a counted summary of a preview reads: "6 tag edits · 2 files moved · new cover". */
export function summary(changes, cover) {
  const tags = changes.filter((c) => c.kind === 'tags').length;
  const moves = changes.filter((c) => c.kind === 'move').length;
  const parts = [];
  if (tags) parts.push(many(tags, '{0} file retagged', '{0} files retagged'));
  if (moves) parts.push(many(moves, '{0} file moved', '{0} files moved'));
  if (cover) parts.push(tr('new cover'));
  return parts.join(' · ');
}
