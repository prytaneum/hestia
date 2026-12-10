import { PlugsIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { useLocation } from '@tanstack/react-router';

import { anchor } from '@/features/onboarding';
import {
  type PageContribution,
  useContributions,
  usePluginIcon,
} from '@/features/plugins';
import { m } from '@/paraglide/messages.js';
import { pluginQueries, usePlugins } from '@/queries/plugin';
import { AccountMenu } from './account-menu';
import { coreNav, isActive, NavLink, settingsItem } from './nav';
import { PinnedSection } from './pinned-section';

function ContributedLink({
  page,
  to,
  active,
}: {
  page: PageContribution;
  to: string;
  active: boolean;
}) {
  const plugin = usePlugins().list?.find((found) => found.id === page.plugin);
  const iconUrl = usePluginIcon(plugin);
  const { data: badges } = useQuery(pluginQueries.badges());
  const badge = badges?.find(
    (found) => found.plugin === page.plugin && found.page === page.id,
  );
  const named = { page: page.title, plugin: plugin?.name ?? page.plugin };
  return (
    <NavLink
      active={active}
      item={{
        to,
        label: () => page.title,
        icon: PlugsIcon,
        match: [to],
        iconUrl,
        ariaLabel: badge
          ? m['app.nav.badge.label']({
              ...named,
              badge:
                badge.count === undefined
                  ? m['app.nav.badge.dot']()
                  : m['app.nav.badge.count']({ count: badge.count }),
            })
          : m['app.nav.contributed'](named),
        badge,
      }}
    />
  );
}

export function Sidebar() {
  const { pathname } = useLocation();
  const pages = useContributions().pages.filter((page) => page.slot === 'nav');
  const builtin = pages.flatMap((page) => page.nav ?? []);
  const added = pages
    .filter((page) => !page.nav)
    .map((page) => ({ page, to: `/plugins/${page.plugin}/${page.id}` }));
  const items = [...coreNav.head, ...builtin, ...coreNav.tail];
  const exact = [
    ...items.map((item) => item.to),
    ...added.map((a) => a.to),
  ].find((to) => to === pathname);

  return (
    <nav className="flex w-52 shrink-0 flex-col border-r border-border bg-sidebar">
      <div className="min-h-0 flex-1 overflow-y-auto">
        <div className="space-y-0.5 p-2" {...anchor('nav')}>
          {items.map((item) => (
            <NavLink
              key={item.to}
              item={item}
              active={exact ? item.to === exact : isActive(pathname, item)}
            />
          ))}
          {added.map(({ page, to }) => (
            <ContributedLink
              key={to}
              page={page}
              to={to}
              active={exact ? to === exact : pathname.startsWith(`${to}/`)}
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
