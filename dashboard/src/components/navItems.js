import { BarChart3, Library, Server, Settings, ShieldCheck, Users } from 'lucide-react';
import { said } from '../language/tr.js';

/** Every page. The three about music are in the header; the ones behind them, about the machinery, are in the menu
    under the person's portrait. */
export const NAV_ITEMS = [
  { id: 'social', label: said('Social'), icon: Users },
  { id: 'library', label: said('Library'), icon: Library },
  { id: 'stats', label: said('Stats'), icon: BarChart3 },
  { id: 'devices', label: said('Devices'), icon: Server, behind: true },
  { id: 'settings', label: said('Settings'), icon: Settings, behind: true },
  { id: 'management', label: said('Server'), icon: ShieldCheck, behind: true, adminOnly: true }
];
