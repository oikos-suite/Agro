import { describe, expect, it } from 'vitest';
import { screen } from '@testing-library/react';
import { copyText } from './clipboard.js';
import { stubDialogs } from './test/dialogs.js';
import { stubClipboard } from './test/fakeServer.js';

stubDialogs();

describe('copyText', () => {
  it('copies and says so when the clipboard accepts', async () => {
    const writeText = stubClipboard();
    expect(await copyText('secret')).toBe(true);
    expect(writeText).toHaveBeenCalledWith('secret');
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('shows the text to copy by hand when the browser refuses', async () => {
    stubClipboard({ refuse: true });
    expect(await copyText('secret', 'Copy your passphrase')).toBe(false);
    expect(screen.getByLabelText('Copy your passphrase', { selector: 'input' }).value).toBe('secret');
  });

  it('shows the text to copy by hand where there is no clipboard at all', async () => {
    Object.defineProperty(navigator, 'clipboard', { value: undefined, configurable: true });
    expect(await copyText('secret')).toBe(false);
    expect(screen.getByLabelText('Copy this', { selector: 'input' }).value).toBe('secret');
  });
});
