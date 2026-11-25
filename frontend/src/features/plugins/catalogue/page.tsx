import { ArrowsClockwiseIcon, PackageIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import type { CatalogueEntry } from '@/api';
import { useSearch } from '@/components/app-shell/search-context';
import { Empty } from '@/components/empty';
import { OfflineState, StaleNotice } from '@/components/offline-state';
import { Page } from '@/components/page';
import { Bone } from '@/components/skeleton';
import { Button, buttonVariants } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { Notice } from '@/components/warning-notice';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';
import {
  pluginCatalogueQueries,
  pluginQueries,
  usePluginNamer,
} from '@/queries/plugin';
import { DeveloperSwitch, PluginFault, PluginViews } from '../components';
import { CatalogueRow } from './row';

function matches(entry: CatalogueEntry, needle: string): boolean {
  return [entry.name, entry.summary, entry.id].some((field) =>
    field.toLowerCase().includes(needle),
  );
}

export function CataloguePage() {
  const browse = useQuery(pluginCatalogueQueries.browse());
  const repositories = useQuery(pluginQueries.repositories());
  const installed = useQuery(pluginQueries.list()).data;
  const nameOf = usePluginNamer();
  const offline = useOffline();
  const { query } = useSearch();
  const catalogue = browse.data;
  const needle = query.trim().toLowerCase();
  const entries = (catalogue?.entries ?? [])
    .filter((entry) => matches(entry, needle))
    .sort((a, b) => (a.name || a.id).localeCompare(b.name || b.id));

  return (
    <Page
      title={m['plugin.manager.title']()}
      subtitle={m['plugin.manager.subtitle']()}
      tabs={<PluginViews />}
      search
      searchPlaceholder={m['app.search.plugins']()}
      actions={
        <>
          <Button
            size="sm"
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
          <DeveloperSwitch />
        </>
      }
      loading={browse.isPending}
      skeleton={
        <div className="space-y-px">
          <Bone className="h-16" />
          <Bone className="h-16" />
          <Bone className="h-16" />
        </div>
      }
    >
      <div className="space-y-4">
        {offline && catalogue && <StaleNotice />}
        <PluginFault error={browse.error} />
        {catalogue?.revoked.map((revoked) => (
          <Notice
            key={`${revoked.repository}:${revoked.id}:${revoked.version}`}
            message={m['plugin.manager.revoked']({
              name: nameOf(revoked.id),
              version: revoked.version,
              repository: revoked.repository,
            })}
            hint={revoked.reason}
          />
        ))}
        {catalogue?.failed.map((failure) => (
          <Notice
            key={failure.repository}
            message={m['plugin.manager.catalogue.failed']({
              repository: failure.repository,
            })}
            hint={failure.detail}
          />
        ))}
        {!offline &&
          catalogue?.stale.map((repository) => (
            <Notice
              key={repository}
              message={m['plugin.manager.catalogue.stale']({ repository })}
            />
          ))}
        {repositories.data?.length === 0 ? (
          <Empty
            icon={PackageIcon}
            action={
              <Link
                to="/plugins/repositories"
                className={buttonVariants({ variant: 'outline', size: 'sm' })}
              >
                {m['plugin.manager.repositories.add.action']()}
              </Link>
            }
          >
            {m['plugin.manager.catalogue.noRepositories']()}
          </Empty>
        ) : entries.length > 0 ? (
          <ul className="divide-y divide-border border border-border">
            {entries.map((entry) => (
              <CatalogueRow
                key={`${entry.repository}:${entry.id}`}
                entry={entry}
                installed={installed?.find(({ id }) => id === entry.id)}
                offline={offline}
              />
            ))}
          </ul>
        ) : catalogue ? (
          <Empty icon={PackageIcon}>
            {needle
              ? m['plugin.manager.catalogue.noMatches']()
              : catalogue.failed.length > 0
                ? m['plugin.manager.catalogue.noneAnswered']()
                : m['plugin.manager.catalogue.none']()}
          </Empty>
        ) : (
          offline && <OfflineState />
        )}
      </div>
    </Page>
  );
}
