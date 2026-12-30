/**
 * Going through the problems one by one: what was accepted or skipped, and what is left. Pure, so it
 * is tested without a page.
 *
 * Problems come in pages and there can be thousands, so accepting a whole kind is kept as the kind's
 * name. `taken` holds the decisions made one by one, in order, so that the last can be taken back.
 */
export const EMPTY = { taken: [], whole: [] };

const of = (queue, kind) => queue.taken.filter((one) => one.kind === kind);
export const isWhole = (queue, kind) => queue.whole.includes(kind);

/** Decides about one problem: `accepted` or not, which skips it. */
export const decide = (queue, { id, kind, fix }, accepted) => ({
  ...queue, taken: [...queue.taken, { id, kind, fixable: !!fix, accepted }]
});

/** Accepts every problem of a kind that has a fix and was not decided yet. */
export const acceptKind = (queue, kind) => ({
  taken: [...queue.taken, { whole: kind }], whole: [...queue.whole, kind]
});

export function takeBack(queue) {
  const last = queue.taken.at(-1);
  return { taken: queue.taken.slice(0, -1), whole: queue.whole.filter((kind) => kind !== last?.whole) };
}

/** Puts the skipped ones back in the queue, and keeps what was accepted. */
export const revisit = (queue) => ({ ...queue, taken: queue.taken.filter((one) => one.whole || one.accepted) });

/** Whether a problem still waits for a decision. */
export const isLeft = (queue, finding) =>
  !(finding.fix && isWhole(queue, finding.kind)) && !queue.taken.some((one) => one.id === finding.id);

/** How many of a kind are left, and how many of those have a fix. */
export function left(queue, { kind, count, fixable }) {
  const done = of(queue, kind);
  const fixesDone = done.filter((one) => one.fixable).length;
  const fixes = isWhole(queue, kind) ? 0 : Math.max(0, fixable - fixesDone);
  return { fixes, all: fixes + Math.max(0, count - fixable - (done.length - fixesDone)) };
}

/** How many problems wait in the review. */
export function accepted(queue, kinds) {
  return kinds.reduce((sum, { kind, fixable }) => {
    const done = of(queue, kind).filter((one) => one.fixable);
    const yes = done.filter((one) => one.accepted).length;
    return sum + (isWhole(queue, kind) ? Math.max(0, fixable - (done.length - yes)) : yes);
  }, 0);
}

/** What to ask the server the fixes of. */
export const asked = (queue) => ({
  ids: queue.taken.filter((one) => one.accepted).map((one) => one.id),
  kinds: queue.whole,
  except: queue.taken.filter((one) => one.id && !one.accepted).map((one) => one.id)
});

/** The kind to go on with after `kind`: itself while it has some left, then the next that does. */
export function nextKind(queue, kinds, kind) {
  const at = Math.max(0, kinds.findIndex((one) => one.kind === kind));
  const order = [...kinds.slice(at), ...kinds.slice(0, at)];
  return order.find((one) => left(queue, one).all > 0)?.kind ?? null;
}
