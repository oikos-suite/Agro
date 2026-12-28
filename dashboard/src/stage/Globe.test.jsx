import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, waitFor } from '@testing-library/react';

const own = { change: vi.fn(), remove: vi.fn() };
const table = { add: vi.fn(() => own) };
const engine = { sleeve: vi.fn(async (url) => `picture of ${url}`), turntable: vi.fn(() => table) };
vi.mock('../../../docs/globe/turntable.js', () => engine);

/** The engine is loaded once for the page, so each test starts from a fresh module. */
const freshGlobe = async () => {
  vi.resetModules();
  return (await import('./Globe.jsx')).default;
};
const told = () => Object.assign({}, ...own.change.mock.calls.map(([changes]) => changes));

beforeEach(() => vi.clearAllMocks());
afterEach(cleanup);

describe('the globe under the dancer', () => {
  it('turns with the music and wears its cover', async () => {
    const Globe = await freshGlobe();
    const { container, rerender, unmount } = render(<Globe planet="snow" artwork="/a.webp" playing record />);
    expect(container.querySelector('img').getAttribute('src')).toBe('/planets/snow.webp');
    await waitFor(() => expect(told()).toEqual({ planet: 'snow', playing: true, image: 'picture of /a.webp' }));
    expect(table.add).toHaveBeenCalledWith(container.querySelector('canvas'), expect.objectContaining({ reach: 1.95 }));

    rerender(<Globe planet="snow" artwork="/a.webp" playing={false} record />);
    expect(told().playing).toBe(false);
    expect(engine.sleeve).toHaveBeenCalledTimes(1);

    unmount();
    expect(own.remove).toHaveBeenCalled();
  });

  it('takes the ring off when there is no record', async () => {
    const Globe = await freshGlobe();
    render(<Globe planet="snow" playing={false} record={false} />);
    await waitFor(() => expect(told()).toEqual({ planet: 'snow', playing: false, image: null }));
    expect(engine.sleeve).not.toHaveBeenCalled();
  });

  it('shows the picture until the first drawing', async () => {
    const Globe = await freshGlobe();
    const { container } = render(<Globe planet="snow" playing record />);
    await waitFor(() => expect(table.add).toHaveBeenCalled());
    expect(container.querySelector('.is-drawn')).toBeNull();
    table.add.mock.lastCall[1].onDrawn(true);
    await waitFor(() => expect(container.querySelector('.is-drawn')).toBeTruthy());
  });

  it('keeps the picture when it cannot be fetched, and asks again for the next planet', async () => {
    const said = vi.spyOn(console, 'error').mockImplementation(() => {});
    engine.turntable.mockImplementationOnce(() => { throw new Error('no answer'); });
    const Globe = await freshGlobe();
    const { container } = render(<Globe planet="snow" playing record />);
    await waitFor(() => expect(said).toHaveBeenCalled());
    expect(container.querySelector('img').getAttribute('src')).toBe('/planets/snow.webp');
    cleanup();
    render(<Globe planet="snow" playing record />);
    await waitFor(() => expect(table.add).toHaveBeenCalled());
    said.mockRestore();
  });

  it('keeps the picture where the browser cannot draw it', async () => {
    engine.turntable.mockReturnValueOnce(null);
    const Globe = await freshGlobe();
    const { container } = render(<Globe planet="snow" playing record />);
    await waitFor(() => expect(engine.turntable).toHaveBeenCalled());
    expect(table.add).not.toHaveBeenCalled();
    expect(container.querySelector('.is-drawn')).toBeNull();
  });
});
