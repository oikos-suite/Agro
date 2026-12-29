import React, { useState, useEffect, useCallback } from 'react';
import { getToken, gql, setRefusalHandler, signOut, whyShutOut } from './api.js';
import { consumeSsoFragment } from './signIn.js';
import { consumeKolbxyzFragment, leaveToConfirm, wordsFor } from './kolbxyz.js';
import { LogOut } from 'lucide-react';
import Header from './components/Header.jsx';
import { NAV_ITEMS } from './components/navItems.js';
import NowBar from './components/NowBar.jsx';
import { openPresence } from './vault.js';
import SignedOut from './SignedOut.jsx';
import SecurityNudge from './SecurityNudge.jsx';
import Arrival from './components/kolbxyz/Arrival.jsx';
import CameBack from './components/kolbxyz/CameBack.jsx';
import SsoArrival from './components/SsoArrival.jsx';
import LinkNudge from './components/kolbxyz/LinkNudge.jsx';
import { useKolbxyzSignIn } from './components/kolbxyz/useKolbxyzSignIn.js';
import AuthStage from './expressive/AuthStage.jsx';
import './setup.css';
import './styles/link.css';
import PageHeader from './expressive/PageHeader.jsx';
import NowStage from './stage/NowStage.jsx';
import { stillPlaying } from './stage/useNowPlaying.js';
import { usePerson } from './friends/people.js';
import EnrolTotpScreen from './EnrolTotpScreen.jsx';

import SocialTab from './tabs/SocialTab.jsx';
import DevicesTab from './tabs/DevicesTab.jsx';
import StatsTab from './tabs/StatsTab.jsx';
import LibraryTab from './tabs/LibraryTab.jsx';
import SettingsTab from './tabs/SettingsTab.jsx';
import ManagementTab from './tabs/ManagementTab.jsx';
import { beforeAsking, follow, useLanguage } from './language/language.js';
import { tr } from './language/tr.js';

/** Who has just come back from signing in elsewhere, by what it left in the address. */
const ARRIVALS = { kolbxyz: Arrival, sso: SsoArrival };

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
 * Reads what a sign-in left in the URL fragment before anything else renders.
 *
 * Run during the first render rather than in an effect, so the app never paints the signed-out
 * screen for a frame on the way back from the identity provider. Each clears the fragment as it
 * reads it. None of it says who came back: the server knows that by a cookie.
 */
const cameBack = consumeKolbxyzFragment();
const ssoResult = consumeSsoFragment();

export default function App() {
  // Everything below is drawn again, in the new words, when the language changes.
  useLanguage();
  const [ssoError, setSsoError] = useState(cameBack?.error || ssoResult?.error || '');
  const [came, setCame] = useState(cameBack?.came ?? ssoResult?.came ?? '');
  const [locked, setLocked] = useState(!getToken());
  /**
   * Raised by any query the server refuses until a second factor exists. Registered once, because
   * the refusal arrives on every query at once rather than on one screen.
   */
  const [needsEnrolment, setNeedsEnrolment] = useState(false);

  useEffect(() => {
    setRefusalHandler((code) => {
      if (code === 'TOTP_ENROLMENT_REQUIRED') setNeedsEnrolment(true);
      if (code === 'CONFIRM_FIRST') leaveToConfirm();
    });
  }, []);
  const [activeTab, setActiveTab] = useState(getTabFromHash());
  const [username, setUsername] = useState('');
  const [role, setRole] = useState('');
  const isAdmin = role === 'admin';

  const [nodes, setNodes] = useState([]);
  // Nothing is playing until the server says so; the now-playing bar shows its own idle text.
  const [lastHandoff, setLastHandoff] = useState(null);

  // Hash-based URL routing
  useEffect(() => {
    const handleHashChange = () => {
      setActiveTab(getTabFromHash());
    };
    window.addEventListener('hashchange', handleHashChange);
    return () => window.removeEventListener('hashchange', handleHashChange);
  }, []);

  const handleTabSelect = (tabId) => {
    setActiveTab(tabId);
    window.location.hash = `#/${tabId}`;
    window.scrollTo(0, 0);
  };

  // The "colour" theme and the night's tint come from the person's own planet. Signed out, they are
  // the little horse's, as on the website.
  const { look } = usePerson(username);
  useEffect(() => {
    document.documentElement.style.setProperty('--tint', (!locked && look?.planet.page) || '');
  }, [look, locked]);

  // Stable, because the Library pages fetch in effects that depend on it and this component
  // re-renders on every poll.
  const lockOut = useCallback(() => {
    setLocked(true);
    if (whyShutOut()) setSsoError(wordsFor(whyShutOut()));
  }, []);

  const handleSignOut = async () => {
    await signOut();
    setLocked(true);
  };

  const poll = useCallback(async () => {
    if (!getToken()) return;
    try {
      // Two round trips rather than one, because both of the other fields are scoped to an
      // account and the server will not accept a stand-in for it. This document used to ask for
      // `registeredNodes`, which is not a field on Query, and for `playbackHandoff(userId: "me")`,
      // where "me" was compared literally against the caller's username and refused. An unknown
      // field is a *validation* error, so the whole document was rejected before anything ran and
      // `me` never resolved -- which is why the dashboard rendered with no username, no devices
      // and empty settings.
      const askedAt = beforeAsking();
      const meRes = await gql(`query Me { me { username role } kolbxyzSignIn { language } }`);
      if (!meRes || !meRes.ok) return;
      const meData = (await meRes.json())?.data;
      if (!meData?.me) return;

      const who = meData.me.username;
      setUsername(who);
      setRole(meData.me.role || 'member');
      await follow(meData.kolbxyzSignIn?.language, askedAt);

      const res = await gql(
        `query AgroState($who: String!) {
          activeNodes(userId: $who) { deviceId clientType petname isOnline lanAddress currentTrack }
          playbackHandoff(userId: $who) { trackTitle artistName albumName artworkUrl positionMs durationMs isPlaying updatedAt deviceId encryptedPayload }
        }`,
        { who }
      );
      const body = await res.json();
      const data = body?.data;
      if (data?.activeNodes) {
        setNodes(data.activeNodes);
      }
      if (data?.playbackHandoff) {
        // A sealed handoff's plain columns are a placeholder; the real ones are inside.
        const opened = await openPresence(data.playbackHandoff.encryptedPayload);
        setLastHandoff({
          title: opened?.trackTitle || data.playbackHandoff.trackTitle || tr('Idle'),
          artist: opened?.artistName || data.playbackHandoff.artistName || '',
          album: opened?.albumName || data.playbackHandoff.albumName || '',
          artworkUrl: opened?.artworkUrl || data.playbackHandoff.artworkUrl || '',
          opened: !!opened,
          positionMs: data.playbackHandoff.positionMs || 0,
          durationMs: data.playbackHandoff.durationMs || 0,
          isPlaying: stillPlaying(data.playbackHandoff, Date.parse(res.headers.get('Date')) || Date.now()),
          deviceId: data.playbackHandoff.deviceId || 'fleet',
          encryptedPayload: data.playbackHandoff.encryptedPayload || null
        });
      }
      setLocked(false);
    } catch (err) {
      if (err.unauthorized) lockOut();
    }
  }, [lockOut]);

  useEffect(() => {
    void poll();
    const interval = setInterval(poll, 4000);
    return () => clearInterval(interval);
  }, [poll]);

  const signIn = useKolbxyzSignIn(username);

  // Before anything else: it may be Wanda that is waiting, whoever is signed in here.
  const JustBack = Object.hasOwn(ARRIVALS, came) ? ARRIVALS[came] : null;
  if (JustBack) {
    return (
      <AuthStage>
        <JustBack
          onSignedIn={() => window.location.reload()}
          onGiveUp={(why) => {
            setSsoError(why);
            setCame('');
          }}
        />
      </AuthStage>
    );
  }

  // Checked before `locked`, and before any tab renders: the account is authenticated but may do
  // nothing until it enrols, so every other screen would be empty.
  if (needsEnrolment && !locked) {
    return <EnrolTotpScreen onEnrolled={() => window.location.reload()} />;
  }

  if (locked) {
    return (
      <SignedOut
        startNow={came === 'signin'}
        ssoError={ssoError}
        onDismissSsoError={() => setSsoError('')}
        onSignedIn={() => {
          setLocked(false);
          window.location.reload();
        }}
      />
    );
  }

  const currentTabItem = NAV_ITEMS.find((item) => item.id === activeTab);
  const onStage = activeTab === 'social';

  return (
    <div className={`app-shell ${lastHandoff && !onStage ? 'has-player' : ''}`}>
      <Header activeTab={activeTab} onTabSelect={handleTabSelect} username={username} isAdmin={isAdmin} withKolbxyz={!!signIn?.linkedTo} />

      <main className={`main-area page-${activeTab}`}>
        {/* The Social page opens on the stage, which carries the page's title itself. */}
        {onStage ? (
          <NowStage username={username} handoff={lastHandoff} nodes={nodes} onUnlocked={poll} />
        ) : (
          <PageHeader title={currentTabItem ? tr(currentTabItem.label) : 'Agro'}>
            {activeTab === 'settings' && (
              <button type="button" className="btn btn-secondary" onClick={handleSignOut}>
                <LogOut size={17} /> {tr('Sign out')}
              </button>
            )}
          </PageHeader>
        )}

        <div className="page-content" key={activeTab}>
          <CameBack
            came={came}
            error={ssoError}
            onClose={() => {
              setCame('');
              setSsoError('');
            }}
          />
          {signIn?.enabled && !signIn.linkedTo && <LinkNudge username={username} signIn={signIn} />}

          {/* Settings has the two-factor card itself, so the suggestion would only repeat it there. A
              passkey is two factors already, so whoever signs in with kolbxyz needs no other. */}
          {activeTab !== 'settings' && signIn && !signIn.enabled && (
            <SecurityNudge isAdmin={isAdmin} onOpenSettings={() => handleTabSelect('settings')} />
          )}

          {activeTab === 'social' && <SocialTab username={username} onUnauthorized={lockOut} />}

          {activeTab === 'devices' && (
            <DevicesTab username={username} nodes={nodes} onChanged={poll} onUnauthorized={lockOut} />
          )}

          {activeTab === 'stats' && (
            <StatsTab username={username} nodes={nodes} onUnauthorized={lockOut} />
          )}

          {activeTab === 'library' && (
            <LibraryTab username={username} isAdmin={isAdmin} devices={nodes} onUnauthorized={lockOut} />
          )}

          {activeTab === 'settings' && (
            <>
              <SettingsTab username={username} signIn={signIn} onUnauthorized={lockOut} />
              {/* Which build this server runs, for bug reports. */}
              <p className="build-line">Agro {import.meta.env.VITE_AGRO_VERSION}</p>
            </>
          )}

          {activeTab === 'management' && isAdmin && (
            <ManagementTab me={username} signIn={signIn} onUnauthorized={lockOut} />
          )}
        </div>
      </main>

      {/* Nothing has played on any device yet: no bar, rather than one saying so. */}
      {lastHandoff && !onStage && <NowBar lastHandoff={lastHandoff} nodes={nodes} onUnlocked={poll} />}
    </div>
  );
}
