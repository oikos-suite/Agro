import { afterEach, beforeEach } from 'vitest';
import { fireEvent, screen, within } from '@testing-library/react';

/**
 * jsdom knows the <dialog> element but neither opens it nor lets its form close it. These are the
 * parts of the browser's behaviour that dialogs.js relies on, and nothing more.
 */
export function stubDialogs() {
  beforeEach(() => {
    HTMLDialogElement.prototype.showModal = function showModal() {
      this.open = true;
      this.querySelector('form')?.addEventListener('submit', (event) => {
        event.preventDefault();
        this.close(event.submitter?.value);
      });
    };
    HTMLDialogElement.prototype.close = function close(value) {
      if (value !== undefined) this.returnValue = value;
      this.open = false;
      this.dispatchEvent(new Event('close'));
    };
  });
  afterEach(() => {
    for (const dialog of document.querySelectorAll('dialog')) dialog.remove();
    delete HTMLDialogElement.prototype.showModal;
    delete HTMLDialogElement.prototype.close;
  });
}

/** Types into the open question, if it asks for something, and presses `action`. */
export async function answerDialog(action, typed) {
  const dialog = within(await screen.findByRole('dialog'));
  if (typed !== undefined) fireEvent.change(dialog.getByRole('textbox'), { target: { value: typed } });
  fireEvent.click(dialog.getByRole('button', { name: action }));
}
