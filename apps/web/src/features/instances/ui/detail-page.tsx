import { WarningCircleIcon } from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';
import { cn } from 'cn';

import type { Instance, QuickPlay } from '@/api/instance';
import { DetailHero } from '@/components/detail/detail-hero';
import { EmptyState } from '@/components/empty-state';
import { ButtonGroup } from '@/components/ui/button-group';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { errorMessage } from '@/lib/errors';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { isNotFound } from '../model/errors';
import { DEFAULT_TAB } from '../model/routes';
import { isBusy, isCrash } from '../model/status';
import { useInstance } from '../queries/instances';
import { useQuickPlaySupport } from '../queries/quick-play';
import { useInstanceStatus, useLaunchInstance } from '../queries/session';
import { type InstanceTabEntry, instanceTabs } from '../registry';
import { DetailMeta } from './detail-meta';
import { QuickPlayMenu } from './detail-play-menu';
import { DuplicateInstanceDialog } from './duplicate-dialog';
import { ExportDialog } from './export-dialog';
import { InstanceActionsMenu, RemoveInstanceDialog } from './instance-actions';
import { InstanceIcon } from './instance-icon';
import { LaunchControl } from './launch-control';
import { LaunchNotice } from './launch-notice';
import { InstanceSettingsDialog, SettingsButton } from './settings-dialog';
import { StatusBadge } from './status-badge';

const TRIGGER =
  'h-auto flex-none px-0 py-3 after:bg-ember group-data-horizontal/tabs:after:-bottom-px';

interface TabProps {
  tab: string;
  onTabChange: (tab: string) => void;
}

export function InstanceDetailPage({
  id,
  ...props
}: TabProps & { id: string }) {
  const query = useInstance(id);

  if (query.isPending) {
    return (
      <div className="flex flex-col gap-4">
        <Skeleton className="h-8 w-64" />
        <Skeleton className="h-40" />
      </div>
    );
  }

  if (!query.data) {
    return (
      <EmptyState
        className="h-full"
        icon={<WarningCircleIcon />}
        description={
          isNotFound(query.error)
            ? m['app.instances.not_found']()
            : errorMessage(query.error)
        }
      />
    );
  }

  return <InstanceDetail instance={query.data} {...props} />;
}

function InstanceDetail({
  instance,
  tab,
  onTabChange,
}: TabProps & { instance: Instance }) {
  const status = useInstanceStatus(instance.id);
  const support = useQuickPlaySupport(instance);
  const launch = useLaunchInstance();
  const navigate = useNavigate();
  const tabs = useRegistry(instanceTabs);
  const busy = isBusy(status);
  const active = tabs.some((entry) => entry.id === tab) ? tab : DEFAULT_TAB;
  const failed = status?.state === 'failed' || isCrash(status);
  const play = (quickPlay?: QuickPlay) =>
    launch.mutate({ id: instance.id, quickPlay });

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        media={<InstanceIcon instance={instance} size="2xl" />}
        name={instance.name}
        notice={failed && <LaunchNotice instance={instance} status={status} />}
        status={<StatusBadge status={status} />}
        meta={<DetailMeta instance={instance} />}
        actions={
          <>
            <ButtonGroup>
              <LaunchControl instance={instance} status={status} />
              <QuickPlayMenu
                instanceId={instance.id}
                busy={busy}
                support={support}
                play={play}
              />
            </ButtonGroup>
            <SettingsButton instanceId={instance.id} />
            <InstanceActionsMenu instance={instance} />
          </>
        }
      />

      <Tabs
        value={active}
        onValueChange={(value) => onTabChange(value as string)}
        className="min-h-0 flex-1 gap-0"
      >
        <TabsList
          variant="line"
          className="h-auto w-full justify-start gap-6 p-0"
        >
          {tabs.map((entry) => (
            <TabsTrigger key={entry.id} value={entry.id} className={TRIGGER}>
              {entry.label()}
              {entry.useCount && (
                <TabCount useCount={entry.useCount} instanceId={instance.id} />
              )}
            </TabsTrigger>
          ))}
        </TabsList>

        {tabs.map((entry) => (
          <TabsContent
            key={entry.id}
            value={entry.id}
            className={cn('flex flex-col pt-4', entry.fill && 'min-h-0')}
          >
            <entry.content
              instance={instance}
              status={status}
              busy={busy}
              support={support}
              play={play}
            />
          </TabsContent>
        ))}
      </Tabs>

      <InstanceSettingsDialog />
      <ExportDialog />
      <DuplicateInstanceDialog
        onDuplicated={() => navigate({ to: '/instances' })}
      />
      <RemoveInstanceDialog onRemoved={() => navigate({ to: '/instances' })} />
    </div>
  );
}

function TabCount({
  useCount,
  instanceId,
}: {
  useCount: NonNullable<InstanceTabEntry['useCount']>;
  instanceId: string;
}) {
  const count = useCount(instanceId);
  if (!count) return null;
  return (
    <span className="bg-muted px-1.5 text-[10px] font-semibold text-muted-foreground tabular-nums">
      {count}
    </span>
  );
}
