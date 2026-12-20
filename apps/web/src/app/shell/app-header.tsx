import { Link, useLocation, useMatches } from '@tanstack/react-router';
import { Fragment } from 'react';

import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { SidebarTrigger } from '@/components/ui/sidebar';
import { WindowControls } from '@/components/window-controls';
import { ActivityMenu } from '@/features/activity';
import { useRegistry } from '@/lib/registry';

import { activeItem, navItems } from './nav';

export function AppHeader() {
  const { pathname } = useLocation();
  const page = activeItem(pathname, useRegistry(navItems));
  const crumbs = useMatches({
    select: (matches) =>
      matches.flatMap((match) =>
        match.staticData.crumb
          ? [
              {
                id: match.id,
                Crumb: match.staticData.crumb,
                params: match.params,
              },
            ]
          : [],
      ),
  });

  return (
    <header
      data-tauri-drag-region
      className="flex h-14 shrink-0 items-stretch border-b border-border select-none"
    >
      <div className="grid w-14 shrink-0 place-items-center border-r border-border">
        <SidebarTrigger className="text-muted-foreground" />
      </div>

      {page && (
        <Breadcrumb
          className="flex min-w-0 items-center px-4"
          data-tauri-drag-region
        >
          <BreadcrumbList className="flex-nowrap">
            <BreadcrumbItem>
              {crumbs.length > 0 ? (
                <BreadcrumbLink render={<Link to={page.to} />}>
                  {page.label()}
                </BreadcrumbLink>
              ) : (
                <BreadcrumbPage>{page.label()}</BreadcrumbPage>
              )}
            </BreadcrumbItem>
            {crumbs.map(({ id, Crumb, params }) => (
              <Fragment key={id}>
                <BreadcrumbSeparator />
                <BreadcrumbItem className="min-w-0">
                  <BreadcrumbPage className="truncate">
                    <Crumb params={params as Record<string, string>} />
                  </BreadcrumbPage>
                </BreadcrumbItem>
              </Fragment>
            ))}
          </BreadcrumbList>
        </Breadcrumb>
      )}

      <div className="flex-1" data-tauri-drag-region />

      <ActivityMenu />
      <WindowControls />
    </header>
  );
}
