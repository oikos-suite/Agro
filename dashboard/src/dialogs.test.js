import { describe, expect, it } from 'vitest';
import { fireEvent, screen } from '@testing-library/react';
import { askText, askYes, tell } from './dialogs.js';
import { answerDialog, stubDialogs } from './test/dialogs.js';

stubDialogs();

describe('questions', () => {
  it('gives back what was typed, starting from the current value', async () => {
    const answer = askText('What should this device be called?', { value: 'Laptop' });
    expect(screen.getByRole('textbox').value).toBe('Laptop');
    await answerDialog('Save', 'Kitchen');
    expect(await answer).toBe('Kitchen');
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('gives back nothing when a question for text is cancelled', async () => {
    const answer = askText('What should this device be called?', { value: 'Laptop' });
    await answerDialog('Cancel');
    expect(await answer).toBeNull();
  });

  it('is a yes only from its own button', async () => {
    const yes = askYes('Delete “Mix”?', { action: 'Delete' });
    await answerDialog('Delete');
    expect(await yes).toBe(true);

    const cancelled = askYes('Delete “Mix”?', { action: 'Delete' });
    await answerDialog('Cancel');
    expect(await cancelled).toBe(false);

    const outside = askYes('Delete “Mix”?', { action: 'Delete' });
    fireEvent.click(screen.getByRole('dialog'));
    expect(await outside).toBe(false);
  });

  it("shows other people's words as text, never as markup", () => {
    void tell('<img src=x>', { text: '<b>bold</b>' });
    expect(document.querySelector('dialog img, dialog b')).toBeNull();
    expect(screen.getByRole('heading').textContent).toBe('<img src=x>');
  });
});
