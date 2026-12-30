import { useEffect, useState } from 'react';
import { PAGE, listFindings } from './tidyApi.js';
import { isLeft, isWhole } from './queue.js';

/**
 * The problem to decide about: the first of a kind that waits, fetching pages as they are used up.
 * `check` changes when the server has made a new list, and starts over. Undefined while it is fetched.
 * `total` is the kind as the status counts it. The server lists the ones with a fix first, so once
 * they are all accepted the pages start after them.
 */
export function useFindings(total, check, queue, onFail) {
  const kind = total?.kind;
  const from = total && isWhole(queue, kind) ? total.fixable : 0;
  const list = `${check} ${kind} ${from}`;
  const [pages, setPages] = useState({ list: '', found: [], more: true });
  const { found, more } = pages.list === list ? pages : { found: [], more: true };
  const current = found.find((finding) => isLeft(queue, finding));
  const wanted = !!kind && !current && more;

  useEffect(() => {
    if (!wanted) return undefined;
    let live = true;
    listFindings(kind, from + found.length)
      .then((next) => live && setPages({ list, found: [...found, ...next], more: next.length === PAGE }))
      .catch((failure) => live && onFail(failure));
    return () => {
      live = false;
    };
    // `found` only changes along with its length.
  }, [wanted, kind, from, list, found.length]); // eslint-disable-line react-hooks/exhaustive-deps

  return current;
}
