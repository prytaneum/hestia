import { HardDrivesIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';
import { cn } from 'cn';

import type { Remote } from '@/api/daemon';
import type { Server, ServerRef } from '@/api/server';
import { DetailHero } from '@/components/detail/detail-hero';
import { EmptyState } from '@/components/empty-state';
import { ButtonGroup } from '@/components/ui/button-group';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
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
import { type ServerTabEntry, serverTabs } from '../registry';
import { DetailMeta } from './detail-meta';
import { DuplicateServerDialog } from './duplicate-dialog';
import { LaunchControl, PowerMenu } from './launch-control';
import { RemoveServerDialog, ServerActionsMenu } from './server-actions';
import { ServerNotice } from './server-notice';
import { ServerSettingsDialog, SettingsButton } from './settings-dialog';
import { ChangeSoftwareDialog } from './software-change-dialog';
import { SoftwareIcon } from './software-icon';
import { StatusBadge } from './status-badge';

const TRIGGER =
  'h-auto flex-none px-0 py-3 after:bg-ember group-data-horizontal/tabs:after:-bottom-px';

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
  const active = tabs.some((entry) => entry.id === tab)
    ? tab
    : DEFAULT_SERVER_TAB;
  const online = remote.state === 'connected';
  useConsoleStream(server);
  useStatsStream([remote]);

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        media={<SoftwareIcon software={server.software} size="2xl" />}
        name={server.name}
        notice={<ServerNotice server={server} remote={remote} />}
        status={
          online &&
          !isPreparing(server.status) && <StatusBadge status={server.status} />
        }
        meta={<DetailMeta server={server} remote={remote} />}
        actions={
          <>
            <ButtonGroup>
              <LaunchControl server={server} disabled={!online} />
              <PowerMenu server={server} disabled={!online} />
            </ButtonGroup>
            <SettingsButton server={server} disabled={!online} />
            <ServerActionsMenu server={server} remote={remote} />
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
                <TabCount useCount={entry.useCount} server={server} />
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
            <entry.content server={server} remote={remote} />
          </TabsContent>
        ))}
      </Tabs>

      <ServerSettingsDialog />
      <ChangeSoftwareDialog />
      <DuplicateServerDialog
        onDuplicated={() => navigate({ to: '/servers' })}
      />
      <RemoveServerDialog onRemoved={() => navigate({ to: '/servers' })} />
    </div>
  );
}

function TabCount({
  useCount,
  server,
}: {
  useCount: NonNullable<ServerTabEntry['useCount']>;
  server: Server;
}) {
  const count = useCount(server);
  if (!count) return null;
  return (
    <span className="bg-muted px-1.5 text-[10px] font-semibold text-muted-foreground tabular-nums">
      {count}
    </span>
  );
}
