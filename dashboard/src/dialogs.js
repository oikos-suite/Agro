/**
 * Questions asked in the page's own look rather than in the browser's: `askText`, `askYes` and
 * `tell`. Each opens one native <dialog>, which brings the focus trap, Escape and the backdrop with
 * it, and resolves once it has closed. Built straight on the document so that any code can ask,
 * not only a component. Everything is set as text, never as markup: names in here are other
 * people's words.
 */
import { tr } from './language/tr.js';

function make(tag, className, text = '') {
  const element = document.createElement(tag);
  element.className = className;
  element.textContent = text;
  return element;
}

function open({ title, text, field, action, danger = false, cancel = tr('Cancel') }) {
  return new Promise((resolve) => {
    const dialog = make('dialog', 'ask');
    const form = make('form', 'ask-form');
    form.method = 'dialog';
    form.append(make('h2', 'ask-title', title));
    dialog.setAttribute('aria-label', title);
    // A blank line in the text starts a new paragraph.
    for (const part of (text ?? '').split('\n\n').filter(Boolean)) form.append(make('p', 'ask-text', part));

    let input = null;
    if (field) {
      input = make('input', 'form-input ask-input');
      input.value = field.value ?? '';
      input.readOnly = !!field.readOnly;
      input.setAttribute('aria-label', title);
      form.append(input);
    }

    const buttons = make('div', 'ask-buttons');
    if (cancel) {
      const no = make('button', 'btn btn-secondary', cancel);
      no.type = 'button';
      no.addEventListener('click', () => dialog.close(''));
      buttons.append(no);
    }
    const yes = make('button', `btn ${danger ? 'btn-danger' : 'btn-primary'}`, action);
    yes.value = 'yes';
    buttons.append(yes);
    form.append(buttons);

    dialog.append(form);
    // A click on the backdrop lands on the dialog itself, never on what is inside it.
    dialog.addEventListener('click', (event) => event.target === dialog && dialog.close(''));
    dialog.addEventListener('close', () => {
      dialog.remove();
      const agreed = dialog.returnValue === 'yes';
      resolve(input ? (agreed ? input.value : null) : agreed);
    });
    document.body.append(dialog);
    dialog.showModal();
    input?.select();
  });
}

/** Resolves what was typed, or null when the question was closed without an answer. */
export const askText = (title, { text, value, action = tr('Save'), danger } = {}) =>
  open({ title, text, field: { value }, action, danger });

/** Resolves true only when the action's own button was pressed. */
export const askYes = (title, { text, action, danger = true }) => open({ title, text, action, danger });

/** Something to read, or a text to copy by hand when `copy` is given. */
export const tell = (title, { text, copy } = {}) =>
  open({ title, text, field: copy === undefined ? null : { value: copy, readOnly: true }, action: tr('Done'), cancel: '' });
