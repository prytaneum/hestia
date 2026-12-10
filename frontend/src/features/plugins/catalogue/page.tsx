import {
  ArrowsClockwiseIcon,
  DownloadSimpleIcon,
  MagnifyingGlassIcon,
  PackageIcon,
} from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import type { CatalogueEntry } from '@/api';
import { Notice } from '@/components/display/warning-notice';
import { Empty } from '@/components/layout/empty';
import { OfflineState, StaleNotice } from '@/components/layout/offline-state';
import { useSearch } from '@/components/layout/search-context';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';
import { pluginCatalogueQueries, pluginQueries } from '@/queries/plugin';
import {
  NoRepositories,
  PLUGIN_GRID,
  PluginFault,
  PluginManager,
  RepositoryNotices,
} from '../components';
import { InstallById } from '../review';
import { CatalogueCard } from './card';

function matches(entry: CatalogueEntry, needle: string): boolean {
  return [entry.name, entry.summary, entry.id].some((field) =>
    field.toLowerCase().includes(needle),
  );
}

export function CataloguePage() {
  const browse = useQuery(pluginCatalogueQueries.browse());
  const repositories = useQuery(pluginQueries.repositories());
  const installed = useQuery(pluginQueries.list()).data;
  const offline = useOffline();
  const { query } = useSearch();
  const [byId, setById] = useState(false);
  const catalogue = browse.data;
  const needle = query.trim().toLowerCase();
  const entries = (catalogue?.entries ?? [])
    .filter((entry) => matches(entry, needle))
    .sort((a, b) => (a.name || a.id).localeCompare(b.name || b.id));

  return (
    <PluginManager
      search
      searchPlaceholder={m['app.search.plugins']()}
      actions={
        <>
          <Button
            size="sm"
            variant="outline"
            disabled={offline || browse.isFetching}
            onClick={() => void browse.refetch()}
          >
            {browse.isFetching ? (
              <Spinner />
            ) : (
              <ArrowsClockwiseIcon aria-hidden />
            )}
            {m['plugin.manager.catalogue.refresh']()}
          </Button>
          <Button size="sm" disabled={offline} onClick={() => setById(true)}>
            <DownloadSimpleIcon aria-hidden />
            {m['plugin.manager.install.byId.action']()}
          </Button>
        </>
      }
      loading={browse.isPending && !offline}
    >
      {byId && <InstallById onClose={() => setById(false)} />}
      {offline && catalogue && <StaleNotice />}
      <PluginFault error={browse.error} />
      <RepositoryNotices
        revoked={catalogue?.revoked}
        failed={catalogue?.failed}
        failedMessage={m['plugin.manager.catalogue.failed']}
      />
      {!offline &&
        catalogue?.stale.map((repository) => (
          <Notice
            key={repository}
            message={m['plugin.manager.catalogue.stale']({ repository })}
          />
        ))}
      {repositories.data?.length === 0 ? (
        <NoRepositories>
          {m['plugin.manager.catalogue.noRepositories']()}
        </NoRepositories>
      ) : entries.length > 0 ? (
        <div className={PLUGIN_GRID}>
          {entries.map((entry) => (
            <CatalogueCard
              key={`${entry.repository}:${entry.id}`}
              entry={entry}
              installed={installed?.find(({ id }) => id === entry.id)}
              offline={offline}
            />
          ))}
        </div>
      ) : catalogue ? (
        <Empty
          className="flex-1"
          icon={needle ? MagnifyingGlassIcon : PackageIcon}
        >
          {needle
            ? m['plugin.manager.catalogue.noMatches']()
            : catalogue.failed.length > 0
              ? m['plugin.manager.catalogue.noneAnswered']()
              : m['plugin.manager.catalogue.none']()}
        </Empty>
      ) : (
        offline && <OfflineState className="flex-1" />
      )}
    </PluginManager>
  );
}
