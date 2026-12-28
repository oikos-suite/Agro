import { BarChart3, Library, Server, Settings, ShieldCheck, Users } from 'lucide-react';

/** Every page, in one flat list: no menus, no hidden entries. */
export const NAV_ITEMS = [
  { id: 'social', label: 'Social', icon: Users },
  { id: 'library', label: 'Library', icon: Library },
  { id: 'stats', label: 'Stats', icon: BarChart3 },
  { id: 'devices', label: 'Devices', icon: Server },
  { id: 'settings', label: 'Settings', icon: Settings },
  { id: 'management', label: 'Server', icon: ShieldCheck, adminOnly: true }
];
