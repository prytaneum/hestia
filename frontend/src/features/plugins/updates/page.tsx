import {
  ArrowsClockwiseIcon,
  CheckCircleIcon,
  PackageIcon,
} from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { Empty } from '@/components/empty';
import { OfflineState, StaleNotice } from '@/components/offline-state';
import { Button, buttonVariants } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { Notice } from '@/components/warning-notice';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';
import { pluginQueries, usePluginNamer } from '@/queries/plugin';
import { PLUGIN_GRID, PluginFault, PluginManager } from '../components';
import { UpdateCard } from './card';

export function UpdatesPage() {
  const checked = useQuery(pluginQueries.updates());
  const repositories = useQuery(pluginQueries.repositories());
  const nameOf = usePluginNamer();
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
      {result?.revoked.map((revoked) => (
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
      {result?.failed.map((failure) => (
        <Notice
          key={failure.repository}
          message={m['plugin.manager.updates.failed']({
            repository: failure.repository,
          })}
          hint={failure.detail}
        />
      ))}
      {noRepositories ? (
        <Empty
          className="flex-1"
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
          {m['plugin.manager.updates.noRepositories']()}
        </Empty>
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
