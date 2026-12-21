import type { Icon } from '@phosphor-icons/react';
import type { LinkProps } from '@tanstack/react-router';

import { type Contribution, createRegistry } from '@/lib/registry';

export interface NavGroup extends Contribution {
  label: () => string;
}

export interface NavItem extends Contribution {
  group: string;
  to: NonNullable<LinkProps['to']>;
  label: () => string;
  icon: Icon;
  useVisible?: () => boolean;
}

export const navGroups = createRegistry<NavGroup>();

export const navItems = createRegistry<NavItem>();

export function isActive(pathname: string, item: NavItem): boolean {
  if (item.to === '/') return pathname === '/';
  return pathname === item.to || pathname.startsWith(`${item.to}/`);
}

export function activeItem(
  pathname: string,
  items: readonly NavItem[],
): NavItem | undefined {
  return items.find((item) => isActive(pathname, item));
}
