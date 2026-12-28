/**
 * What the pages rely on and jsdom lacks. It lays nothing out, so there is no size to report and
 * nowhere to scroll to.
 */
globalThis.ResizeObserver = class {
  observe() {}
  disconnect() {}
};
window.scrollTo = () => {};
