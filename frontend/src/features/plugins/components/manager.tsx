import type { ReactNode } from 'react';
import { Page } from '@/components/layout/page';
import { CardGridSkeleton } from '@/components/layout/skeleton';
import { m } from '@/paraglide/messages.js';
import { PluginSections } from './sections';

export const PLUGIN_GRID = 'grid grid-cols-1 gap-3 xl:grid-cols-2';

export function PluginManager({
  search,
  searchPlaceholder,
  actions,
  loading = false,
  children,
}: {
  search?: boolean;
  searchPlaceholder?: string;
  actions?: ReactNode;
  loading?: boolean;
  children: ReactNode;
}) {
  return (
    <Page
      title={m['plugin.manager.title']()}
      subtitle={m['plugin.manager.subtitle']()}
      search={search}
      searchPlaceholder={searchPlaceholder}
      actions={actions}
    >
      <div className="flex min-h-full flex-col gap-5">
        <PluginSections />
        {loading ? (
          <CardGridSkeleton grid={PLUGIN_GRID} count={4} card="h-24" />
        ) : (
          children
        )}
      </div>
    </Page>
  );
}
