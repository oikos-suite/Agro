import { useCallback, useEffect, useState } from 'react';
import { cancelCheck, startCheck, tidyStatus } from './tidyApi.js';

const POLL_MS = 600;

/**
 * The check as the server tells it, asked again and again only while one is running. `status` is null
 * until the first answer. `onFail` hears every refusal, a lapsed unlock among them.
 */
export function useCheck(unlocked, onFail) {
  const [status, setStatus] = useState(null);
  const running = !!status && status.phase !== 'idle';

  const reload = useCallback(
    () => tidyStatus().then(setStatus).catch(onFail),
    [onFail]
  );

  useEffect(() => {
    if (unlocked) void reload();
  }, [unlocked, reload]);

  // One question at a time: the next is asked once the last is answered.
  useEffect(() => {
    if (!unlocked || !running) return undefined;
    const timer = setTimeout(reload, POLL_MS);
    return () => clearTimeout(timer);
  }, [unlocked, running, status, reload]);

  const start = () => startCheck().then(setStatus).catch((failure) => {
    onFail(failure);
    // Started elsewhere, by another tab or person: show that one.
    return failure.code === 'EDIT_CHECKING' ? reload() : undefined;
  });
  const cancel = () => cancelCheck().catch(onFail);
  return { status, running, reload, start, cancel };
}
