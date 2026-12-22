import { Link } from '@tanstack/react-router';
import { cn } from 'cn';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { formatBytes, formatPercent } from '@/lib/format';

import { serverAddress } from '../model/address';
import { isPreparing } from '../model/status';
import { useSoftwareName } from '../queries/software';
import { useLiveUsage } from '../queries/stats';
import { LaunchBar } from './launch-bar';
import { LaunchControl } from './launch-control';
import { ServerContextMenu } from './server-actions';
import { SoftwareIcon } from './software-icon';
import { StatusBadge } from './status-badge';

interface ItemProps {
  server: Server;
  remote: Remote;
}

export function ServerTile({ server, remote }: ItemProps) {
  const software = useSoftwareName(server);
  const online = remote.state === 'connected';
  const { status } = server;

  return (
    <ServerContextMenu server={server} remote={remote}>
      <div
        className={cn(
          'group relative flex flex-col overflow-hidden border bg-card transition-colors has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring',
          online && status.state === 'running'
            ? 'border-ember'
            : 'border-border hover:border-ember/40',
          !online && 'opacity-50',
        )}
      >
        <div className="relative w-full shrink-0 border-b border-border">
          <SoftwareIcon
            software={server.software}
            size="full"
            className="ring-0 transition-[filter] group-hover:brightness-90"
          />
          {online && (
            <LaunchBar
              status={status}
              className="absolute inset-x-0 bottom-0 h-7"
            />
          )}
        </div>

        <div className="w-full min-w-0 p-3 pt-2.5">
          <ServerLink server={server} />
          <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
            {`${software} · ${server.gameVersion}`}
          </span>
          <span className="mt-0.5 block truncate text-[11px] text-muted-foreground">
            {serverAddress(server, remote)}
          </span>
        </div>

        {online && !isPreparing(status) && (
          <>
            <div className="absolute top-2 left-2">
              <StatusBadge status={status} overlay />
            </div>
            <div className="pointer-events-none absolute inset-x-0 top-0 z-10 aspect-square opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100">
              <div className="absolute right-3 bottom-3 grid *:pointer-events-auto">
                <LaunchControl server={server} size="square" />
              </div>
            </div>
          </>
        )}
      </div>
    </ServerContextMenu>
  );
}

export function ServerRow({ server, remote }: ItemProps) {
  const software = useSoftwareName(server);
  const online = remote.state === 'connected';
  const usage = useLiveUsage(server);
  const { status } = server;

  return (
    <ServerContextMenu server={server} remote={remote}>
      <div
        className={cn(
          'group relative flex items-center gap-3 overflow-hidden px-3 py-2.5 transition-colors hover:bg-muted/40 has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring has-[a:focus-visible]:ring-inset',
          !online && 'opacity-50',
        )}
      >
        <SoftwareIcon software={server.software} size="lg" />

        <div className="min-w-0 flex-1">
          <ServerLink server={server} />
          <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
            {`${software} · ${server.gameVersion} · ${serverAddress(server, remote)}`}
          </span>
        </div>

        {online && status.state === 'running' && usage && (
          <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
            {`${formatPercent(usage.cpu / 100)} · ${formatBytes(usage.memory)}`}
          </span>
        )}
        {online && !isPreparing(status) && <StatusBadge status={status} />}

        <div className="relative z-10">
          <LaunchControl server={server} size="sm" disabled={!online} />
        </div>
      </div>
    </ServerContextMenu>
  );
}

function ServerLink({ server }: { server: Server }) {
  return (
    <Link
      to="/servers/$remote/$serverId"
      params={{ remote: server.remote, serverId: server.id }}
      className="block truncate text-sm font-semibold outline-none after:absolute after:inset-0"
    >
      {server.name}
    </Link>
  );
}
