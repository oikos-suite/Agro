import { useRef, useState } from 'react';
import { LogOut } from 'lucide-react';
import Avatar from '../Avatar.jsx';
import { usePerson } from '../friends/people.js';
import AgroLogo from './AgroLogo.jsx';
import LanguageButton from './LanguageButton.jsx';
import ThemeButton from './ThemeButton.jsx';
import { NAV_ITEMS } from './navItems.js';
import { useLanguage } from '../language/language.js';
import { tr } from '../language/tr.js';

const IN_FRONT = NAV_ITEMS.filter((item) => !item.behind);
const BEHIND = NAV_ITEMS.filter((item) => item.behind);

/**
 * The top of every page: the brand, the pages about music, and who is in. Their portrait opens a menu
 * with the other pages, the language, the theme and the way out. On a phone the pages move to the
 * bottom of the screen, under the thumb (expressive/phone.css).
 */
export default function Header({ activeTab, onTabSelect, username, isAdmin, onSignOut }) {
  const { name } = usePerson(username);
  useLanguage();
  const portrait = useRef(null);
  const [place, setPlace] = useState({});

  function underThePortrait() {
    const { bottom, right } = portrait.current.getBoundingClientRect();
    setPlace({ top: bottom + 8, right: document.documentElement.clientWidth - right });
  }

  const entry = ({ id, label, icon: Icon }, how) => (
    <button key={id} type="button" {...how} onClick={() => onTabSelect(id)} aria-current={activeTab === id ? 'page' : undefined}>
      <Icon size={21} aria-hidden="true" />
      <span>{tr(label)}</span>
    </button>
  );
  const line = { className: 'you-line', popoverTarget: 'you', popoverTargetAction: 'hide' };

  return (
    <header className="app-header">
      <button type="button" className="brand" onClick={() => onTabSelect('social')}>
        <AgroLogo size={32} />
        <span>Agro</span>
      </button>

      <nav className="app-nav" aria-label={tr('Pages')}>
        {IN_FRONT.map((item) => entry(item, { className: 'nav-item' }))}
      </nav>

      <button ref={portrait} type="button" className="who-chip" popoverTarget="you" onClick={underThePortrait} aria-label={tr('{0}: settings and more', name)}>
        <Avatar username={username} size={40} />
        <span>{name || '…'}</span>
      </button>

      <div id="you" className="you" popover="auto" style={place}>
        {BEHIND.filter((item) => !item.adminOnly || isAdmin).map((item) => entry(item, line))}
        <div className="you-foot">
          <LanguageButton />
          <ThemeButton />
          <button type="button" {...line} onClick={onSignOut}>
            <LogOut size={18} aria-hidden="true" />
            <span>{tr('Sign out')}</span>
          </button>
        </div>
      </div>
    </header>
  );
}
