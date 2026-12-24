import {
  HardDrivesIcon,
  PlayIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import type { Remote } from '@/api/daemon';
import type { Server, ServerRef } from '@/api/server';
import { DetailHero } from '@/components/detail/detail-hero';
import { DetailTabs } from '@/components/detail/detail-tabs';
import { EmptyState } from '@/components/empty-state';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { Skeleton } from '@/components/ui/skeleton';
import {
  DaemonGate,
  linkLabel,
  RecoverButton,
  remoteLabel,
  useRemotes,
} from '@/features/daemon';
import { errorMessage } from '@/lib/errors';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { DEFAULT_SERVER_TAB } from '../model/routes';
import { isPreparing } from '../model/status';
import { useConsoleStream } from '../queries/console';
import { useServer } from '../queries/servers';
import { useStatsStream } from '../queries/stats';
import { serverTabs } from '../registry';
import { playStore } from '../store';
import { DetailMeta } from './detail-meta';
import { DuplicateServerDialog } from './duplicate-dialog';
import { LaunchControl, PowerMenu } from './launch-control';
import { PackDialog } from './pack-dialog';
import { PlayDialog } from './play-dialog';
import { TaskDialogs } from './schedule-dialog';
import { RemoveServerDialog, ServerActionsMenu } from './server-actions';
import { ServerIcon } from './server-icon';
import { ServerNotice } from './server-notice';
import { ServerSettingsDialog, SettingsButton } from './settings-dialog';
import { ChangeSoftwareDialog } from './software-change-dialog';
import { StatusBadge } from './status-badge';

interface DetailProps {
  tab: string;
  onTabChange: (tab: string) => void;
}

export function ServerDetailPage(props: DetailProps & { server: ServerRef }) {
  return (
    <DaemonGate>
      <ServerLoader {...props} />
    </DaemonGate>
  );
}

function ServerLoader({
  server,
  ...props
}: DetailProps & { server: ServerRef }) {
  const remotes = useRemotes();
  const remote = remotes.data?.find(({ name }) => name === server.remote);
  const query = useServer(server);

  if (query.data && remote) {
    return <ServerDetail server={query.data} remote={remote} {...props} />;
  }

  if (remote?.state === 'unreachable') {
    return (
      <EmptyState
        className="h-full"
        icon={<HardDrivesIcon />}
        title={remoteLabel(remote)}
        description={linkLabel(remote)}
        action={<RecoverButton remote={remote} />}
      />
    );
  }

  if (remotes.isPending || (remote && query.isPending)) {
    return (
      <div className="flex flex-col gap-4">
        <Skeleton className="h-8 w-64" />
        <Skeleton className="h-40" />
      </div>
    );
  }

  return (
    <EmptyState
      className="h-full"
      icon={<WarningCircleIcon />}
      description={
        query.error ? errorMessage(query.error) : m['app.servers.not_found']()
      }
    />
  );
}

function ServerDetail({
  server,
  remote,
  tab,
  onTabChange,
}: DetailProps & { server: Server; remote: Remote }) {
  const navigate = useNavigate();
  const tabs = useRegistry(serverTabs);
  const online = remote.state === 'connected';
  useConsoleStream(server);
  useStatsStream([remote]);

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        media={<ServerIcon server={server} size="2xl" />}
        name={server.name}
        notice={<ServerNotice server={server} remote={remote} />}
        status={
          online &&
          !isPreparing(server.status) && <StatusBadge status={server.status} />
        }
        meta={<DetailMeta server={server} remote={remote} />}
        actions={
          <>
            {online && server.status.state === 'running' && (
              <Button
                variant="ember"
                onClick={() => playStore.actions.open(server)}
              >
                <PlayIcon weight="fill" data-icon="inline-start" />
                {m['app.servers.play.play']()}
              </Button>
            )}
            <ButtonGroup>
              <LaunchControl server={server} disabled={!online} />
              <PowerMenu server={server} disabled={!online} />
            </ButtonGroup>
            <SettingsButton server={server} disabled={!online} />
            <ServerActionsMenu server={server} remote={remote} />
          </>
        }
      />

      <DetailTabs
        tabs={tabs}
        tab={tab}
        fallback={DEFAULT_SERVER_TAB}
        onTabChange={onTabChange}
        subject={server}
      >
        {(entry) => <entry.content server={server} remote={remote} />}
      </DetailTabs>

      <ServerSettingsDialog />
      <PlayDialog />
      <TaskDialogs />
      <ChangeSoftwareDialog />
      <PackDialog />
      <DuplicateServerDialog
        onDuplicated={() => navigate({ to: '/servers' })}
      />
      <RemoveServerDialog onRemoved={() => navigate({ to: '/servers' })} />
    </div>
  );
}
