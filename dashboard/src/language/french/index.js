/** Everything the dashboard says, in French. It says “vous”, as Wanda does. */
import { DEVICES } from './devices.js';
import { EDITOR } from './editor.js';
import { IMPORTS } from './imports.js';
import { LIBRARY } from './library.js';
import { SERVER } from './server.js';
import { SETTINGS } from './settings.js';
import { SHELL } from './shell.js';
import { SIGN_IN } from './signIn.js';
import { SOCIAL } from './social.js';
import { STATS } from './stats.js';
import { TIDY } from './tidy.js';
import { TOLD } from './told.js';

/** By subject, so that a text said twice is found: `TOLD` is what the server says. */
export const SUBJECTS = {
  DEVICES, EDITOR, IMPORTS, LIBRARY, SERVER, SETTINGS, SHELL, SIGN_IN, SOCIAL, STATS, TIDY, TOLD
};

export const FRENCH = Object.assign({}, ...Object.values(SUBJECTS));
