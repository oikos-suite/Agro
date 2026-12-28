import { beforeEach, describe, expect, it, vi } from 'vitest';
import { currentTheme, wearKeptTheme, wearTheme } from './theme.js';

beforeEach(() => {
  localStorage.clear();
  delete document.documentElement.dataset.theme;
  vi.unstubAllGlobals();
});

describe('the theme', () => {
  it('follows the system until someone chooses', () => {
    vi.stubGlobal('matchMedia', () => ({ matches: true }));
    wearKeptTheme();
    expect(document.documentElement.dataset.theme).toBeUndefined();
    expect(currentTheme()).toBe('night');
    vi.stubGlobal('matchMedia', () => ({ matches: false }));
    expect(currentTheme()).toBe('cream');
  });

  it('is remembered in this browser once chosen', () => {
    wearTheme('colour');
    delete document.documentElement.dataset.theme;
    wearKeptTheme();
    expect(currentTheme()).toBe('colour');
  });

  it('ignores a kept value it does not know', () => {
    localStorage.setItem('agro.theme', 'neon');
    wearKeptTheme();
    expect(document.documentElement.dataset.theme).toBeUndefined();
  });

  it('still changes where nothing can be stored', () => {
    const refuse = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('blocked');
    });
    wearTheme('night');
    expect(currentTheme()).toBe('night');
    refuse.mockRestore();
  });
});
