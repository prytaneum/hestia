import { WarningCircleIcon } from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import type { Instance, QuickPlay } from '@/api/instance';
import { DetailHero } from '@/components/detail/detail-hero';
import { DetailTabs } from '@/components/detail/detail-tabs';
import { EmptyState } from '@/components/empty-state';
import { ButtonGroup } from '@/components/ui/button-group';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { isNotFound } from '../model/errors';
import { DEFAULT_TAB } from '../model/routes';
import { isBusy, isCrash } from '../model/status';
import { useInstance } from '../queries/instances';
import { useQuickPlaySupport } from '../queries/quick-play';
import { useInstanceStatus, useLaunchInstance } from '../queries/session';
import { instanceTabs } from '../registry';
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

      <DetailTabs
        tabs={tabs}
        tab={tab}
        fallback={DEFAULT_TAB}
        onTabChange={onTabChange}
        subject={instance.id}
      >
        {(entry) => (
          <entry.content
            instance={instance}
            status={status}
            busy={busy}
            support={support}
            play={play}
          />
        )}
      </DetailTabs>

      <InstanceSettingsDialog />
      <ExportDialog />
      <DuplicateInstanceDialog
        onDuplicated={() => navigate({ to: '/instances' })}
      />
      <RemoveInstanceDialog onRemoved={() => navigate({ to: '/instances' })} />
    </div>
  );
}
