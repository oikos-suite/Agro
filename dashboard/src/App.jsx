import { useCallback, useState } from 'react';
import { consumeSsoFragment } from './signIn.js';
import { consumeKolbxyzFragment } from './kolbxyz.js';
import { forgetPeople } from './friends/people.js';
import { useLanguage } from './language/language.js';
import Visit from './Visit.jsx';
import './setup.css';
import './styles/link.css';

/**
 * What a sign-in left in the URL fragment, read before anything renders.
 *
 * Here rather than in an effect, so the app never paints the signed-out screen for a frame on the
 * way back from the identity provider. Each clears the fragment as it reads it. None of it says who
 * came back: the server knows that by a cookie.
 */
const arrived = consumeKolbxyzFragment() ?? consumeSsoFragment();

/**
 * One visit after another, in the same page: whoever has just signed in starts with nothing of
 * whoever was here before, without the page being loaded a second time.
 */
export default function App() {
  // Everything below is drawn again, in the new words, when the language changes.
  useLanguage();
  const [visit, setVisit] = useState({ number: 0, ...arrived });

  const startOver = useCallback(() => {
    forgetPeople();
    window.scrollTo(0, 0);
    setVisit(({ number }) => ({ number: number + 1 }));
  }, []);

  return <Visit key={visit.number} arrivedBy={visit.came} refusal={visit.error} onStartOver={startOver} />;
}
