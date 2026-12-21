import { Link, useLocation } from '@tanstack/react-router';
import { LazyMotion } from 'motion/react';
import * as m from 'motion/react-m';

import {
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/components/ui/sidebar';

import { isActive, type NavItem } from './nav';

const loadFeatures = () =>
  import('./motion-features').then((mod) => mod.default);

const MARKER_TRANSITION = { duration: 0.24, ease: [0.16, 1, 0.3, 1] } as const;

export function NavLinks({ items }: { items: readonly NavItem[] }) {
  const { pathname } = useLocation();

  return (
    <LazyMotion features={loadFeatures} strict>
      <SidebarMenu>
        {items.map((item) => (
          <NavLink
            key={item.id}
            item={item}
            active={isActive(pathname, item)}
          />
        ))}
      </SidebarMenu>
    </LazyMotion>
  );
}

function NavLink({ item, active }: { item: NavItem; active: boolean }) {
  const visible = item.useVisible?.() ?? true;
  if (!visible) return null;
  const Icon = item.icon;
  return (
    <SidebarMenuItem>
      <SidebarMenuButton
        isActive={active}
        tooltip={item.label()}
        className="relative"
        render={<Link to={item.to} />}
      >
        {active && (
          <m.span
            layoutId="nav-active"
            transition={MARKER_TRANSITION}
            className="absolute top-1/2 left-0 h-4 w-0.5 -translate-y-1/2 bg-ember"
          />
        )}
        <Icon weight={active ? 'fill' : 'regular'} />
        <span>{item.label()}</span>
      </SidebarMenuButton>
    </SidebarMenuItem>
  );
}
