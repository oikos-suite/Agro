import Section from '../expressive/Section.jsx';
import { useSectionLink } from '../expressive/useSectionLink.js';
import AccountSettingsTab from './AccountSettingsTab.jsx';
import LinksTab from './LinksTab.jsx';
import ImportHistorySection from './settings/ImportHistorySection.jsx';
import { tr } from '../language/tr.js';

/**
 * The account's own settings, and the share links it has made, on one page. Links had a tab of
 * their own, but they are set up once and seldom revisited, so they sit at the bottom here, and
 * `#/settings/links` or an old `#/links` link scrolls to them. `#/settings/import` opens on the
 * history import.
 */
export default function SettingsTab({ username, signIn, onUnauthorized }) {
  useSectionLink('settings', { links: 'links' });
  return (
    <>
      <AccountSettingsTab username={username} signIn={signIn} onUnauthorized={onUnauthorized} />
      <Section id="import" title={tr('Import history')}>
        <ImportHistorySection username={username} onUnauthorized={onUnauthorized} />
      </Section>
      <Section id="links" title={tr('Share links')}>
        <LinksTab username={username} onUnauthorized={onUnauthorized} />
      </Section>
    </>
  );
}
