// Which server the charts are asked of: reading an address, and remembering the one chosen.
const STORAGE_KEY = 'agro_charts_server';

/** What was typed, as the address of a server without a slash at its end. Null when it is not a web address. */
function addressOf(text) {
  const typed = text.trim();
  if (!typed || /\s/.test(typed)) return null; // (some browsers would take the space)
  try {
    const { origin, pathname } = new URL(/^https?:\/\//i.test(typed) ? typed : `https://${typed}`);
    return origin + pathname.replace(/\/$/, '');
  } catch {
    return null;
  }
}

function storedServer() {
  try {
    return addressOf(localStorage.getItem(STORAGE_KEY) ?? '');
  } catch {
    return null;
  }
}

function storeServer(address) {
  try {
    localStorage.setItem(STORAGE_KEY, address);
  } catch {
    // Private browsing, blocked storage, etc. The choice still holds for this page load, so there
    // is nothing to recover from here.
  }
}
