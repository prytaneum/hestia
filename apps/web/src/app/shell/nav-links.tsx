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
        {items.map((item) => {
          const active = isActive(pathname, item);
          const Icon = item.icon;
          return (
            <SidebarMenuItem key={item.id}>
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
        })}
      </SidebarMenu>
    </LazyMotion>
  );
}
