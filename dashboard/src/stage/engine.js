let engine;

/**
 * What draws the planets: the same code as the website's, fetched only once a planet is on the page.
 * One table for the whole dashboard, because a browser only allows a few canvases on the graphics
 * card. `table` is null where it has none.
 */
export function load() {
  engine ??= import('../../../docs/globe/turntable.js')
    .then(({ sleeve, turntable }) => ({ sleeve, table: turntable() }))
    .catch((error) => {
      engine = undefined; // a lost connection, most likely: the next planet asks again
      throw error;
    });
  return engine;
}
