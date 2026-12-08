import { useCallback, useEffect, useRef, useState } from 'react';
import { batchChanges, listBatches, undoBatch } from './editApi.js';

const POLL_MS = 700;
const RUNNING = new Set(['applying', 'undoing']);

/** One batch as the journal tells it: `{ id, state, note, changes: [{ change, done }] }`. */
async function read(id) {
  const [history, changes] = await Promise.all([listBatches(), batchChanges(id)]);
  const row = history.find((b) => b.id === id);
  return { id, state: row?.state ?? 'applying', note: row?.note ?? '', changes };
}

async function settle(id, onUpdate, alive) {
  for (;;) {
    const run = await read(id);
    if (!alive()) return run;
    onUpdate(run);
    if (!RUNNING.has(run.state)) return run;
    await new Promise((resolve) => setTimeout(resolve, POLL_MS));
  }
}

/**
 * Runs batches one after the other and follows each through the journal until it settles.
 *
 * `start(steps)` takes functions that each start a batch and resolve to its id; a batch begins only
 * once the one before it has applied. `runs` holds one entry per step (null until it starts), for
 * the Apply card's progress. `undo()` reverses them newest first, which is the only order the
 * server allows.
 */
export function useBatches() {
  const [runs, setRuns] = useState([]);
  const [error, setError] = useState('');
  const [phase, setPhase] = useState('idle');
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);
  const alive = () => mounted.current;

  const update = (index) => (run) => setRuns((all) => all.map((r, i) => (i === index ? run : r)));

  const start = useCallback(async (steps) => {
    setPhase('applying');
    setError('');
    setRuns(steps.map(() => null));
    try {
      for (let i = 0; i < steps.length; i += 1) {
        const { batchId } = await steps[i]();
        const run = await settle(batchId, update(i), alive);
        if (run.state !== 'applied') {
          if (alive()) setPhase('failed');
          return;
        }
      }
      if (alive()) setPhase('applied');
    } catch (failure) {
      if (!alive()) return;
      setError(failure.message);
      setPhase('failed');
    }
  }, []);

  const undo = useCallback(async () => {
    setPhase('undoing');
    setError('');
    try {
      for (let i = runs.length - 1; i >= 0; i -= 1) {
        const run = runs[i];
        if (!run || run.state === 'undone') continue;
        await undoBatch(run.id);
        const back = await settle(run.id, update(i), alive);
        if (back.state !== 'undone') {
          if (alive()) setPhase('failed');
          return;
        }
      }
      if (alive()) setPhase('undone');
    } catch (failure) {
      if (!alive()) return;
      setError(failure.message);
      setPhase('failed');
    }
  }, [runs]);

  return { runs, phase, error, start, undo };
}
