import type { IconWeight } from '@phosphor-icons/react';
import {
  CubeIcon,
  GearSixIcon,
  HardDrivesIcon,
  ImagesIcon,
  PackageIcon,
  PlugsIcon,
  StorefrontIcon,
  TShirtIcon,
} from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { motion } from 'motion/react';
import type { ComponentType } from 'react';

import { registerPage } from '@/features/plugins/registry';
import { layoutMorph } from '@/lib/motion';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';

export interface NavItem {
  to: string;
  label: () => string;
  icon: ComponentType<{ weight?: IconWeight; className?: string }>;
  match: string[];
  iconUrl?: string;
  ariaLabel?: string;
  badge?: { count?: number };
}

const BADGE_COUNT_MAX = 99;

function NavBadge({ count }: { count?: number }) {
  if (count === undefined) {
    return <span aria-hidden className="ml-auto size-2 bg-ember" />;
  }
  return (
    <span
      aria-hidden
      className="ml-auto min-w-4.5 bg-ember px-1 text-center text-[10px] leading-4.5 font-medium text-ember-foreground"
    >
      {count > BADGE_COUNT_MAX ? `${BADGE_COUNT_MAX}+` : count}
    </span>
  );
}

export const coreNav = {
  head: [
    { to: '/', label: m['app.nav.library'], icon: PackageIcon, match: ['/'] },
  ],
  tail: [
    {
      to: '/skins',
      label: m['app.nav.skins'],
      icon: TShirtIcon,
      match: ['/skins'],
    },
    {
      to: '/plugins',
      label: m['app.nav.plugins'],
      icon: PlugsIcon,
      match: ['/plugins'],
    },
  ],
} satisfies Record<string, NavItem[]>;

registerPage({
  plugin: 'content',
  id: 'browse',
  nav: {
    to: '/browse',
    label: m['app.nav.browse'],
    icon: StorefrontIcon,
    match: ['/browse'],
  },
});
registerPage({
  plugin: 'instances',
  id: 'instances',
  nav: {
    to: '/instances',
    label: m['app.nav.instances'],
    icon: CubeIcon,
    match: ['/instances'],
  },
});
registerPage({
  plugin: 'servers',
  id: 'servers',
  nav: {
    to: '/servers',
    label: m['app.nav.servers'],
    icon: HardDrivesIcon,
    match: ['/servers'],
  },
});
registerPage({
  plugin: 'instances',
  id: 'screenshots',
  nav: {
    to: '/screenshots',
    label: m['app.nav.screenshots'],
    icon: ImagesIcon,
    match: ['/screenshots'],
  },
});

export const settingsItem: NavItem = {
  to: '/settings',
  label: m['app.nav.settings'],
  icon: GearSixIcon,
  match: ['/settings'],
};

export function isActive(
  pathname: string,
  item: { to: string; match: string[] },
) {
  if (pathname === item.to) return true;
  return item.match.some(
    (prefix) => prefix !== '/' && pathname.startsWith(prefix),
  );
}

export function NavLink({ item, active }: { item: NavItem; active: boolean }) {
  const { icon: Icon, to, label, iconUrl, ariaLabel, badge } = item;
  return (
    <Link
      to={to}
      aria-label={ariaLabel}
      aria-current={active ? 'page' : undefined}
      className={cn(
        'relative flex items-center gap-2.5 px-3 py-2 text-sm transition-colors outline-none focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset',
        active
          ? 'bg-muted font-medium text-foreground'
          : 'text-muted-foreground hover:bg-muted/60 hover:text-foreground',
      )}
    >
      {active && (
        <motion.span
          layoutId="nav-active"
          transition={layoutMorph}
          className="absolute top-1/2 left-0 -mt-2.5 h-5 w-0.5 bg-ember"
        />
      )}
      {iconUrl ? (
        <img src={iconUrl} alt="" className="size-4.5 object-contain" />
      ) : (
        <Icon weight={active ? 'fill' : 'regular'} className="size-4.5" />
      )}
      {label()}
      {badge && <NavBadge count={badge.count} />}
    </Link>
  );
}
