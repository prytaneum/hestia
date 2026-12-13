import type { Icon } from '@phosphor-icons/react';
import {
  CubeIcon,
  GearSixIcon,
  HardDrivesIcon,
  ImagesIcon,
  PackageIcon,
  StorefrontIcon,
  TShirtIcon,
} from '@phosphor-icons/react';
import type { LinkProps } from '@tanstack/react-router';

import { m } from '@/paraglide/messages.js';

export interface NavItem {
  to: NonNullable<LinkProps['to']>;
  label: () => string;
  icon: Icon;
}

export interface NavGroup {
  label: () => string;
  items: NavItem[];
}

export const navGroups: NavGroup[] = [
  {
    label: m['app.groups.launcher'],
    items: [
      { to: '/', label: m['app.nav.library'], icon: PackageIcon },
      { to: '/browse', label: m['app.nav.browse'], icon: StorefrontIcon },
      { to: '/instances', label: m['app.nav.instances'], icon: CubeIcon },
      { to: '/servers', label: m['app.nav.servers'], icon: HardDrivesIcon },
    ],
  },
  {
    label: m['app.groups.profile'],
    items: [
      { to: '/skins', label: m['app.nav.skins'], icon: TShirtIcon },
      { to: '/screenshots', label: m['app.nav.screenshots'], icon: ImagesIcon },
    ],
  },
];

export const settingsItem: NavItem = {
  to: '/settings',
  label: m['app.nav.settings'],
  icon: GearSixIcon,
};

export function isActive(pathname: string, item: NavItem): boolean {
  if (item.to === '/') return pathname === '/';
  return pathname === item.to || pathname.startsWith(`${item.to}/`);
}

export function activeItem(pathname: string): NavItem | undefined {
  return [...navGroups.flatMap((group) => group.items), settingsItem].find(
    (item) => isActive(pathname, item),
  );
}
