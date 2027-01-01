import { useEffect, useState } from 'react';
import Header from './components/Header.jsx';
import { NAV_ITEMS } from './components/navItems.js';
import Notices from './components/Notices.jsx';
import NowBar from './components/NowBar.jsx';
import PageHeader from './expressive/PageHeader.jsx';
import { tr } from './language/tr.js';
import SocialTab from './tabs/SocialTab.jsx';
import DevicesTab from './tabs/DevicesTab.jsx';
import StatsTab from './tabs/StatsTab.jsx';
import LibraryTab from './tabs/LibraryTab.jsx';
import SettingsTab from './tabs/SettingsTab.jsx';
import ManagementTab from './tabs/ManagementTab.jsx';

const MOVED_TABS = { popular: 'stats', backups: 'devices', links: 'settings' };

function getTabFromHash() {
  // Only the first segment names the tab; the Library tab routes the rest itself.
  const first = window.location.hash.replace(/^#\/?/, '').trim().split('/')[0];
  // Tabs that moved into another one: the tab it lives in now reads the old link to open its page.
  const hash = MOVED_TABS[first] ?? first;
  const valid = NAV_ITEMS.map((item) => item.id);
  return valid.includes(hash) ? hash : 'social';
}

/**
 * The pages, for whoever is signed in. `account` is what `useAccount` knows of them, and `came`
 * and `error` what a trip to sign in came to, until `onNoticed`.
 */
export default function Dashboard({ account, signIn, came, error, onNoticed, onSignOut, onUnauthorized }) {
  const { username, role, nodes, lastHandoff, poll } = account;
  const isAdmin = role === 'admin';
  const [activeTab, setActiveTab] = useState(getTabFromHash);

  // Hash-based URL routing
  useEffect(() => {
    const handleHashChange = () => setActiveTab(getTabFromHash());
    window.addEventListener('hashchange', handleHashChange);
    return () => window.removeEventListener('hashchange', handleHashChange);
  }, []);

  const handleTabSelect = (tabId) => {
    setActiveTab(tabId);
    window.location.hash = `#/${tabId}`;
    window.scrollTo(0, 0);
  };

  const currentTabItem = NAV_ITEMS.find((item) => item.id === activeTab);
  const atHome = activeTab === 'social';
  const notices = (
    <Notices
      page={activeTab}
      username={username}
      isAdmin={isAdmin}
      signIn={signIn}
      came={came}
      error={error}
      onClose={onNoticed}
      onOpenSettings={() => handleTabSelect('settings')}
    />
  );

  return (
    <div className={`app-shell ${atHome ? 'at-home' : ''} ${lastHandoff && !atHome ? 'has-player' : ''}`}>
      <Header activeTab={activeTab} onTabSelect={handleTabSelect} username={username} isAdmin={isAdmin} onSignOut={onSignOut} />

      <main className={`main-area page-${activeTab}`}>
        {/* The home carries its title itself, and says what there is to say under the planet. */}
        {!atHome && <PageHeader title={currentTabItem ? tr(currentTabItem.label) : 'Agro'} />}

        <div className="page-content" key={activeTab}>
          {!atHome && notices}

          {atHome && (
            <SocialTab username={username} handoff={lastHandoff} nodes={nodes} onUnlocked={poll} onUnauthorized={onUnauthorized}>
              {notices}
            </SocialTab>
          )}

          {activeTab === 'devices' && (
            <DevicesTab username={username} nodes={nodes} onChanged={poll} onUnauthorized={onUnauthorized} />
          )}

          {activeTab === 'stats' && (
            <StatsTab username={username} nodes={nodes} onUnauthorized={onUnauthorized} />
          )}

          {activeTab === 'library' && (
            <LibraryTab username={username} isAdmin={isAdmin} devices={nodes} onUnauthorized={onUnauthorized} />
          )}

          {activeTab === 'settings' && (
            <>
              <SettingsTab username={username} signIn={signIn} onUnauthorized={onUnauthorized} />
              {/* Which build this server runs, for bug reports. */}
              <p className="build-line">Agro {import.meta.env.VITE_AGRO_VERSION}</p>
            </>
          )}

          {activeTab === 'management' && isAdmin && (
            <ManagementTab me={username} signIn={signIn} onUnauthorized={onUnauthorized} />
          )}
        </div>
      </main>

      {/* Nothing has played on any device yet: no bar, rather than one saying so. */}
      {lastHandoff && !atHome && <NowBar lastHandoff={lastHandoff} nodes={nodes} onUnlocked={poll} />}
    </div>
  );
}
