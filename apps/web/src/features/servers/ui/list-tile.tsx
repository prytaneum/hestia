import type { LinkProps } from '@tanstack/react-router';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import {
  CollectionRow,
  CollectionTile,
} from '@/components/collection/collection-item';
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
  const settled = online && !isPreparing(status);

  return (
    <ServerContextMenu server={server} remote={remote}>
      <CollectionTile
        icon={
          <SoftwareIcon
            software={server.software}
            size="full"
            className="ring-0"
          />
        }
        name={server.name}
        page={pageOf(server)}
        version={`${software} · ${server.gameVersion}`}
        detail={serverAddress(server, remote)}
        progress={
          online && (
            <LaunchBar
              status={status}
              className="absolute inset-x-0 bottom-0 h-7"
            />
          )
        }
        status={settled && <StatusBadge status={status} overlay />}
        control={settled && <LaunchControl server={server} size="square" />}
        active={online && status.state === 'running'}
        dimmed={!online}
      />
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
      <CollectionRow
        icon={<SoftwareIcon software={server.software} size="lg" />}
        name={server.name}
        page={pageOf(server)}
        version={`${software} · ${server.gameVersion}`}
        detail={serverAddress(server, remote)}
        status={
          online && (
            <>
              {status.state === 'running' && usage && (
                <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
                  {`${formatPercent(usage.cpu / 100)} · ${formatBytes(usage.memory)}`}
                </span>
              )}
              {!isPreparing(status) && <StatusBadge status={status} />}
            </>
          )
        }
        control={<LaunchControl server={server} size="sm" disabled={!online} />}
        dimmed={!online}
      />
    </ServerContextMenu>
  );
}

function pageOf({ remote, id }: Server): LinkProps {
  return {
    to: '/servers/$remote/$serverId',
    params: { remote, serverId: id },
  };
}
