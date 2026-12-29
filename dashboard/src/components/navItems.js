import { BarChart3, Library, Server, Settings, ShieldCheck, Users } from 'lucide-react';
import { said } from '../language/tr.js';

/** Every page, in one flat list: no menus, no hidden entries. */
export const NAV_ITEMS = [
  { id: 'social', label: said('Social'), icon: Users },
  { id: 'library', label: said('Library'), icon: Library },
  { id: 'stats', label: said('Stats'), icon: BarChart3 },
  { id: 'devices', label: said('Devices'), icon: Server },
  { id: 'settings', label: said('Settings'), icon: Settings },
  { id: 'management', label: said('Server'), icon: ShieldCheck, adminOnly: true }
];
