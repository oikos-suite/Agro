import { useEffect, useRef, useState } from 'react';
import Avatar from '../Avatar.jsx';
import { usePerson } from '../friends/people.js';
import AgroLogo from './AgroLogo.jsx';
import ThemeButton from './ThemeButton.jsx';
import { NAV_ITEMS } from './navItems.js';

/**
 * The top of every page: the brand, the pages in one pill, the theme and who is signed in. On a
 * phone the pill moves to the bottom of the screen, under the thumb (expressive/phone.css).
 */
export default function Header({ activeTab, onTabSelect, username, isAdmin }) {
  const { name } = usePerson(username);
  const items = NAV_ITEMS.filter((item) => !item.adminOnly || isAdmin);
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
  }, [activeTab, items.length]);

  return (
    <header className="app-header">
      <button type="button" className="brand" onClick={() => onTabSelect('social')}>
        <AgroLogo size={36} />
        <span>Agro</span>
      </button>

      <nav className="app-nav" ref={navRef} aria-label="Pages">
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
            <span>{label}</span>
          </button>
        ))}
      </nav>

      <div className="app-header-end">
        <ThemeButton />
        <button type="button" className="who-chip" onClick={() => onTabSelect('settings')} aria-label={`Signed in as ${name}. Open settings.`}>
          <Avatar username={username} size={36} />
          <span>{name || '…'}</span>
        </button>
      </div>
    </header>
  );
}
