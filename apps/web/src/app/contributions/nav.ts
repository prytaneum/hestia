import {
  CubeIcon,
  HardDrivesIcon,
  ImagesIcon,
  PackageIcon,
  StorefrontIcon,
  TShirtIcon,
} from '@phosphor-icons/react';

import { m } from '@/paraglide/messages.js';

import { navGroups, navItems } from '../shell/nav';

export function registerNav() {
  navGroups.register(
    { id: 'launcher', order: 10, label: m['app.groups.launcher'] },
    { id: 'profile', order: 20, label: m['app.groups.profile'] },
  );
  navItems.register(
    {
      id: 'library',
      group: 'launcher',
      order: 10,
      to: '/',
      label: m['app.nav.library'],
      icon: PackageIcon,
    },
    {
      id: 'browse',
      group: 'launcher',
      order: 15,
      to: '/browse',
      label: m['app.nav.browse'],
      icon: StorefrontIcon,
    },
    {
      id: 'instances',
      group: 'launcher',
      order: 20,
      to: '/instances',
      label: m['app.nav.instances'],
      icon: CubeIcon,
    },
    {
      id: 'servers',
      group: 'launcher',
      order: 30,
      to: '/servers',
      label: m['app.nav.servers'],
      icon: HardDrivesIcon,
    },
    {
      id: 'skins',
      group: 'profile',
      order: 10,
      to: '/skins',
      label: m['app.nav.skins'],
      icon: TShirtIcon,
    },
    {
      id: 'screenshots',
      group: 'profile',
      order: 20,
      to: '/screenshots',
      label: m['app.nav.screenshots'],
      icon: ImagesIcon,
    },
  );
}
