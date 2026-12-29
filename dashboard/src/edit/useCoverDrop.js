import { useEffect, useState } from 'react';
import { tr } from '../language/tr.js';

/** What the server takes as a cover: see `edit::pictures` on the server. */
export const COVER_TYPES = ['image/jpeg', 'image/png'];
export const MAX_COVER_BYTES = 8 * 1024 * 1024;

/** A picked image, checked, with a URL to show it by; or a reason it cannot be used. */
export function coverFrom(file) {
  if (!COVER_TYPES.includes(file.type)) return { error: tr('A cover is a JPEG or a PNG.') };
  if (file.size > MAX_COVER_BYTES) return { error: tr('That image is over 8 MB.') };
  return { cover: { file, url: URL.createObjectURL(file), name: file.name || tr('Pasted image'), size: file.size, type: file.type } };
}

/**
 * Drop an image anywhere on the editor, or paste one, to make it the cover. Returns the props for
 * the element that takes the drop and whether something is being dragged over it.
 */
export function useCoverDrop(active, onFile) {
  const [dropping, setDropping] = useState(false);

  useEffect(() => {
    if (!active) return undefined;
    const onPaste = (event) => {
      const file = [...(event.clipboardData?.files ?? [])].find((f) => f.type.startsWith('image/'));
      if (file) {
        event.preventDefault();
        onFile(file);
      }
    };
    window.addEventListener('paste', onPaste);
    return () => window.removeEventListener('paste', onPaste);
  }, [active, onFile]);

  const props = active
    ? {
        onDragOver: (event) => {
          if (![...event.dataTransfer.types].includes('Files')) return;
          event.preventDefault();
          setDropping(true);
        },
        onDragLeave: () => setDropping(false),
        onDrop: (event) => {
          const file = event.dataTransfer.files?.[0];
          setDropping(false);
          if (!file) return;
          event.preventDefault();
          onFile(file);
        },
      }
    : {};
  return { dropping, props };
}
