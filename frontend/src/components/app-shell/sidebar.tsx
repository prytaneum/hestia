import { PlugsIcon } from '@phosphor-icons/react';
import { useLocation } from '@tanstack/react-router';

import { anchor } from '@/features/onboarding';
import { useContributions } from '@/features/plugins';
import { usePlugins } from '@/queries/plugin';
import { AccountMenu } from './account-menu';
import { isActive, type NavItem, NavLink, nav, settingsItem } from './nav';
import { PinnedSection } from './pinned-section';

export function Sidebar() {
  const { pathname } = useLocation();
  const { shown } = usePlugins();
  const contributed: NavItem[] = useContributions()
    .pages.filter((page) => page.slot === 'nav')
    .map((page) => {
      const to = `/plugins/${page.plugin}/${page.id}`;
      return { to, label: () => page.title, icon: PlugsIcon, match: [to] };
    });
  const items = [...nav.filter((item) => shown(item.to)), ...contributed];
  const exact = items.find((item) => item.to === pathname);

  return (
    <nav className="flex w-52 shrink-0 flex-col border-r border-border bg-sidebar">
      <div className="min-h-0 flex-1 overflow-y-auto">
        <div className="space-y-0.5 p-2" {...anchor('nav')}>
          {items.map((item) => (
            <NavLink
              key={item.to}
              item={item}
              active={exact ? item === exact : isActive(pathname, item)}
            />
          ))}
        </div>

        <PinnedSection pathname={pathname} />
      </div>

      <div className="flex h-[108px] flex-col gap-0.5 border-t border-border p-2">
        <NavLink
          item={settingsItem}
          active={isActive(pathname, settingsItem)}
        />
        <AccountMenu />
      </div>
    </nav>
  );
}
