import {
  ArrowsClockwiseIcon,
  CheckCircleIcon,
  PackageIcon,
} from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { Empty } from '@/components/empty';
import { OfflineState, StaleNotice } from '@/components/offline-state';
import { Page } from '@/components/page';
import { Bone } from '@/components/skeleton';
import { Button, buttonVariants } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { Notice } from '@/components/warning-notice';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';
import { pluginQueries, usePluginNamer } from '@/queries/plugin';
import { DeveloperSwitch, PluginFault, PluginViews } from '../components';
import { UpdateRow } from './row';

export function UpdatesPage() {
  const checked = useQuery(pluginQueries.updates());
  const repositories = useQuery(pluginQueries.repositories());
  const nameOf = usePluginNamer();
  const offline = useOffline();
  const result = checked.data;
  const noRepositories = repositories.data?.length === 0;

  return (
    <Page
      title={m['plugin.manager.title']()}
      subtitle={m['plugin.manager.subtitle']()}
      tabs={<PluginViews />}
      actions={
        <>
          <Button
            size="sm"
            disabled={offline || checked.isFetching}
            onClick={() => void checked.refetch()}
          >
            {checked.isFetching ? (
              <Spinner />
            ) : (
              <ArrowsClockwiseIcon aria-hidden />
            )}
            {m['plugin.manager.updates.check']()}
          </Button>
          <DeveloperSwitch />
        </>
      }
      loading={checked.isFetching && !result}
      skeleton={
        <div className="space-y-px">
          <Bone className="h-14" />
          <Bone className="h-14" />
          <Bone className="h-14" />
        </div>
      }
    >
      <div className="space-y-4">
        {offline && result && <StaleNotice />}
        <PluginFault error={checked.error} />
        {result?.revoked.map((revoked) => (
          <Notice
            key={`${revoked.repository}:${revoked.id}:${revoked.version}`}
            message={m['plugin.manager.updates.revoked']({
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
            <ul className="divide-y divide-border border border-border">
              {result.updates.map((update) => (
                <UpdateRow key={update.id} update={update} offline={offline} />
              ))}
            </ul>
          ) : (
            <Empty icon={CheckCircleIcon}>
              {result.failed.length > 0
                ? m['plugin.manager.updates.noneAnswered']()
                : m['plugin.manager.updates.none']()}
            </Empty>
          )
        ) : offline ? (
          <OfflineState />
        ) : (
          <Empty icon={ArrowsClockwiseIcon}>
            {m['plugin.manager.updates.unchecked']()}
          </Empty>
        )}
      </div>
    </Page>
  );
}
