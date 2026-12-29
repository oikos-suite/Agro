import { Users, Layers } from 'lucide-react';
import SubTabs from '../expressive/SubTabs.jsx';
import { useSubPage } from '../expressive/useSubPage.js';
import PeopleTab from './PeopleTab.jsx';
import AdminPluginsTab from './AdminPluginsTab.jsx';
import { said } from '../language/tr.js';

const PAGES = [
  { id: 'people', label: said('People'), icon: Users },
  { id: 'features', label: said('Features'), icon: Layers }
];

/** The administrator's page: who may use this server, and which of its features are on. */
export default function ManagementTab({ me, signIn, onUnauthorized }) {
  const [page, openPage] = useSubPage('management', PAGES.map(p => p.id));
  return (
    <>
      <SubTabs pages={PAGES} active={page} onOpen={openPage} />
      {page === 'people' && <PeopleTab me={me} withKolbxyz={!!signIn?.enabled} onUnauthorized={onUnauthorized} />}
      {page === 'features' && <AdminPluginsTab onUnauthorized={onUnauthorized} />}
    </>
  );
}
