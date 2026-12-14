import { CubeIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import type { Instance } from '@/api/instance';
import { DetailHero } from '@/components/detail/detail-hero';
import { EmptyState } from '@/components/empty-state';
import { Badge } from '@/components/ui/badge';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { isNotFound } from '../model/errors';
import { loaderLabel } from '../model/loader';
import type { InstanceTab } from '../model/routes';
import { useInstance } from '../queries/instances';
import { useInstanceStatus } from '../queries/session';
import { InstanceActionsMenu, RemoveInstanceDialog } from './instance-actions';
import { LaunchControl } from './launch-control';
import { LaunchNotice } from './launch-notice';
import { LogsTab } from './logs-tab';
import { OverviewTab } from './overview-tab';
import { InstanceSettingsDialog, SettingsButton } from './settings-dialog';
import { StatusBadge } from './status-badge';

const TRIGGER =
  'h-auto flex-none px-0 py-3 after:bg-ember group-data-horizontal/tabs:after:-bottom-px';

interface TabProps {
  tab: InstanceTab;
  onTabChange: (tab: InstanceTab) => void;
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
  const navigate = useNavigate();
  const failed =
    status?.state === 'failed' ||
    (status?.state === 'exited' && status.code !== null && status.code !== 0);

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        icon={CubeIcon}
        name={instance.name}
        notice={failed && <LaunchNotice instance={instance} status={status} />}
        badges={
          <>
            <Badge variant="secondary" className="uppercase">
              {loaderLabel[instance.loader]()}
            </Badge>
            <Badge variant="outline" className="font-mono">
              {instance.gameVersion}
            </Badge>
            <StatusBadge status={status} />
          </>
        }
        actions={
          <>
            <LaunchControl instance={instance} status={status} />
            <SettingsButton instanceId={instance.id} />
            <InstanceActionsMenu instance={instance} />
          </>
        }
      />

      <Tabs
        value={tab}
        onValueChange={(value) => onTabChange(value as InstanceTab)}
        className="min-h-0 flex-1 gap-0"
      >
        <TabsList
          variant="line"
          className="h-auto w-full justify-start gap-6 border-b border-border p-0"
        >
          <TabsTrigger value="overview" className={TRIGGER}>
            {m['app.instances.tabs.overview']()}
          </TabsTrigger>
          <TabsTrigger value="logs" className={TRIGGER}>
            {m['app.instances.tabs.logs']()}
          </TabsTrigger>
        </TabsList>

        <TabsContent value="overview" className="flex flex-col pt-4">
          <OverviewTab instance={instance} status={status} />
        </TabsContent>
        <TabsContent value="logs" className="flex min-h-0 flex-col pt-4">
          <LogsTab id={instance.id} name={instance.name} />
        </TabsContent>
      </Tabs>

      <InstanceSettingsDialog />
      <RemoveInstanceDialog onRemoved={() => navigate({ to: '/instances' })} />
    </div>
  );
}

export function InstanceCrumb({ params }: { params: Record<string, string> }) {
  const instance = useInstance(params.instanceId);
  return instance.data?.name ?? null;
}
