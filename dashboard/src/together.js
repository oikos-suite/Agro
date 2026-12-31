/** How many documents one request may carry: `MAX_TOGETHER` in `src/graphql_http.rs`. */
const MOST = 8;

/** One answer for each question, as if each had been asked alone. */
async function apart(res, count) {
  const body = await res.json().catch(() => null);
  const { status, headers } = res;
  return Array.from(
    { length: count },
    (_, index) => new Response(JSON.stringify(Array.isArray(body) ? body[index] : body), { status, headers })
  );
}

/**
 * Sends what is asked in the same moment as one request, so that a page opening costs one trip to
 * the server however many of its parts want something. Each part keeps its own question and reads
 * its own answer. `send` takes one question, or an array of them, and resolves to the response.
 */
export function together(send) {
  let asked = [];

  async function go(some) {
    try {
      const alone = some.length === 1;
      const res = await send(alone ? some[0].question : some.map((one) => one.question));
      const answers = alone ? [res] : await apart(res, some.length);
      some.forEach((one, index) => one.resolve(answers[index]));
    } catch (err) {
      for (const one of some) one.reject(err);
    }
  }

  function leave() {
    const all = asked;
    asked = [];
    for (let at = 0; at < all.length; at += MOST) void go(all.slice(at, at + MOST));
  }

  return (question) =>
    new Promise((resolve, reject) => {
      if (asked.length === 0) queueMicrotask(leave);
      asked.push({ question, resolve, reject });
    });
}
