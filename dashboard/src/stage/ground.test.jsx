import { act, cleanup, render, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const own = { change: vi.fn(), remove: vi.fn() };
const table = { add: vi.fn(() => own) };
const engine = { sleeve: vi.fn(), turntable: vi.fn(() => table) };
vi.mock('../../../docs/globe/turntable.js', () => engine);

/** The engine is loaded once for the page, so each test starts from a fresh module. */
const fresh = async () => {
  vi.resetModules();
  return (await import('./Ground.jsx')).default;
};
/** What the ground asked to be drawn with. */
const asked = async () => {
  await waitFor(() => expect(table.add).toHaveBeenCalled());
  return table.add.mock.lastCall[1];
};

beforeEach(() => vi.clearAllMocks());
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  delete document.documentElement.dataset.theme;
});

describe('the ground of the home', () => {
  it('stays the plain hill until it is drawn, and holds still', async () => {
    const Ground = await fresh();
    const { container, unmount } = render(<Ground planet="snow" />);
    const { playing, onDrawn } = await asked();
    expect(playing).toBe(false);
    expect(own.change.mock.calls).toEqual([[{ planet: 'snow' }]]);
    expect(container.querySelector('.is-drawn')).toBeNull();
    act(() => onDrawn(true));
    expect(container.querySelector('.is-drawn')).toBeTruthy();
    unmount();
    expect(own.remove).toHaveBeenCalledOnce();
  });

  it('is as large and as lit as the page’s styles say', async () => {
    const Ground = await fresh();
    render(<Ground planet="snow" />);
    const { ground } = await asked();
    const canvas = document.createElement('canvas');
    document.body.append(canvas);
    canvas.style.transformOrigin = '1344px 396.5px';
    canvas.style.color = 'rgb(255, 0, 255)';
    expect(ground(canvas)).toEqual({ radius: 1344, sky: 396.5, hour: [1, 0, 1] });
    canvas.remove();
  });

  it('is drawn again when night falls, here or on the whole computer', async () => {
    let nightfall;
    const night = { addEventListener: (_, told) => { nightfall = told; }, removeEventListener: vi.fn() };
    vi.stubGlobal('matchMedia', () => night);
    const Ground = await fresh();
    const { unmount } = render(<Ground planet="snow" />);
    await asked();
    document.documentElement.dataset.theme = 'night';
    await waitFor(() => expect(own.change).toHaveBeenCalledTimes(2));
    nightfall();
    expect(own.change).toHaveBeenCalledTimes(3);
    unmount();
    expect(night.removeEventListener).toHaveBeenCalledWith('change', nightfall);
  });

  it('stays the plain hill where the browser cannot draw it, or the drawing cannot be fetched', async () => {
    engine.turntable.mockReturnValueOnce(null);
    let Ground = await fresh();
    render(<Ground planet="snow" />);
    await waitFor(() => expect(engine.turntable).toHaveBeenCalled());
    expect(table.add).not.toHaveBeenCalled();
    cleanup();

    const said = vi.spyOn(console, 'error').mockImplementation(() => {});
    engine.turntable.mockImplementationOnce(() => { throw new Error('no answer'); });
    Ground = await fresh();
    const { container } = render(<Ground planet="snow" />);
    await waitFor(() => expect(said).toHaveBeenCalled());
    expect(container.querySelector('.is-drawn')).toBeNull();
    said.mockRestore();
  });
});
