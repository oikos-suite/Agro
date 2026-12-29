import { useEffect, useRef, useState } from 'react';
import Avatar from '../Avatar.jsx';
import { usePerson } from '../friends/people.js';
import AgroLogo from './AgroLogo.jsx';
import LanguageButton from './LanguageButton.jsx';
import ThemeButton from './ThemeButton.jsx';
import { NAV_ITEMS } from './navItems.js';
import { useLanguage } from '../language/language.js';
import { tr } from '../language/tr.js';

/**
 * The top of every page: the brand, the pages in one pill, the language, the theme and who is in. On a
 * phone the pill moves to the bottom of the screen, under the thumb (expressive/phone.css).
 */
export default function Header({ activeTab, onTabSelect, username, isAdmin, withKolbxyz }) {
  const { name } = usePerson(username);
  const items = NAV_ITEMS.filter((item) => !item.adminOnly || isAdmin);
  const spoken = useLanguage();
  const navRef = useRef(null);
  const [spot, setSpot] = useState(null);

  // One amber pill for the whole list, sprung to the open page. The entries are as wide as their
  // names, so its place is measured rather than counted.
  useEffect(() => {
    const nav = navRef.current;
    const measure = () => {
      const button = nav.querySelector('[aria-current="page"]');
      setSpot(button && { left: button.offsetLeft, width: button.offsetWidth });
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(nav);
    return () => observer.disconnect();
  }, [activeTab, items.length, spoken]);

  return (
    <header className="app-header">
      <button type="button" className="brand" onClick={() => onTabSelect('social')}>
        <AgroLogo size={36} />
        <span>Agro</span>
      </button>

      <nav className="app-nav" ref={navRef} aria-label={tr('Pages')}>
        {spot && (
          <span className="nav-indicator" style={{ width: spot.width, translate: `${spot.left}px 0` }} aria-hidden="true" />
        )}
        {items.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            type="button"
            className="nav-item"
            onClick={() => onTabSelect(id)}
            aria-current={activeTab === id ? 'page' : undefined}
          >
            <Icon size={21} aria-hidden="true" />
            <span>{tr(label)}</span>
          </button>
        ))}
      </nav>

      <div className="app-header-end">
        <LanguageButton everywhere={withKolbxyz} />
        <ThemeButton />
        <button type="button" className="who-chip" onClick={() => onTabSelect('settings')} aria-label={tr('Signed in as {0}. Open settings.', name)}>
          <Avatar username={username} size={36} />
          <span>{name || '…'}</span>
        </button>
      </div>
    </header>
  );
}
