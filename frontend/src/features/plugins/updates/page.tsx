import { ArrowsClockwiseIcon, CheckCircleIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { Empty } from '@/components/layout/empty';
import { OfflineState, StaleNotice } from '@/components/layout/offline-state';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';
import { pluginQueries } from '@/queries/plugin';
import {
  NoRepositories,
  PLUGIN_GRID,
  PluginFault,
  PluginManager,
  RepositoryNotices,
} from '../components';
import { UpdateCard } from './card';

export function UpdatesPage() {
  const checked = useQuery(pluginQueries.updates());
  const repositories = useQuery(pluginQueries.repositories());
  const offline = useOffline();
  const result = checked.data;
  const noRepositories = repositories.data?.length === 0;

  return (
    <PluginManager
      actions={
        <Button
          size="sm"
          disabled={offline || checked.isFetching || noRepositories}
          onClick={() => void checked.refetch()}
        >
          {checked.isFetching ? (
            <Spinner />
          ) : (
            <ArrowsClockwiseIcon aria-hidden />
          )}
          {m['plugin.manager.updates.check']()}
        </Button>
      }
      loading={checked.isFetching && !result}
    >
      {offline && result && <StaleNotice />}
      <PluginFault error={checked.error} />
      <RepositoryNotices
        revoked={result?.revoked}
        failed={result?.failed}
        failedMessage={m['plugin.manager.updates.failed']}
      />
      {noRepositories ? (
        <NoRepositories>
          {m['plugin.manager.updates.noRepositories']()}
        </NoRepositories>
      ) : result ? (
        result.updates.length > 0 ? (
          <div className={PLUGIN_GRID}>
            {result.updates.map((update) => (
              <UpdateCard key={update.id} update={update} offline={offline} />
            ))}
          </div>
        ) : (
          <Empty className="flex-1" icon={CheckCircleIcon}>
            {result.failed.length > 0
              ? m['plugin.manager.updates.noneAnswered']()
              : m['plugin.manager.updates.none']()}
          </Empty>
        )
      ) : offline ? (
        <OfflineState className="flex-1" />
      ) : (
        <Empty
          className="flex-1"
          icon={ArrowsClockwiseIcon}
          action={
            <Button
              size="sm"
              variant="outline"
              onClick={() => void checked.refetch()}
            >
              {m['plugin.manager.updates.check']()}
            </Button>
          }
        >
          {m['plugin.manager.updates.unchecked']()}
        </Empty>
      )}
    </PluginManager>
  );
}
