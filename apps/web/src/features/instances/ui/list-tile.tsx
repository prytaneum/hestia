import type { LinkProps } from '@tanstack/react-router';

import type { Instance, InstanceStatus } from '@/api/instance';
import {
  CollectionRow,
  CollectionTile,
} from '@/components/collection/collection-item';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { isPreparing } from '../model/status';
import { useLoaderName } from '../queries/catalog';
import { InstanceContextMenu } from './instance-actions';
import { InstanceIcon } from './instance-icon';
import { LaunchBar } from './launch-bar';
import { LaunchControl } from './launch-control';
import { StatusBadge } from './status-badge';

interface ItemProps {
  instance: Instance;
  status: InstanceStatus | undefined;
}

export function InstanceTile({ instance, status }: ItemProps) {
  const loader = useLoaderName(instance.loader);
  const settled = !isPreparing(status);

  return (
    <InstanceContextMenu instance={instance}>
      <CollectionTile
        icon={
          <InstanceIcon
            instance={instance}
            size="full"
            className="bg-muted/40 ring-0"
          />
        }
        name={instance.name}
        page={pageOf(instance)}
        version={`${loader} · ${instance.gameVersion}`}
        detail={playedLabel(instance)}
        progress={
          <LaunchBar
            status={status}
            className="absolute inset-x-0 bottom-0 h-7"
          />
        }
        status={settled && <StatusBadge status={status} overlay />}
        control={
          settled && (
            <LaunchControl instance={instance} status={status} size="square" />
          )
        }
        active={status?.state === 'running'}
      />
    </InstanceContextMenu>
  );
}

export function InstanceRow({ instance, status }: ItemProps) {
  const loader = useLoaderName(instance.loader);

  return (
    <InstanceContextMenu instance={instance}>
      <CollectionRow
        icon={<InstanceIcon instance={instance} size="lg" />}
        name={instance.name}
        page={pageOf(instance)}
        version={`${loader} · ${instance.gameVersion}`}
        detail={playedLabel(instance)}
        status={<StatusBadge status={status} />}
        control={
          <LaunchControl instance={instance} status={status} size="sm" />
        }
      />
    </InstanceContextMenu>
  );
}

function pageOf({ id }: Instance): LinkProps {
  return { to: '/instances/$instanceId', params: { instanceId: id } };
}

function playedLabel(instance: Instance) {
  return instance.lastPlayedAt
    ? m['app.instances.last_played']({
        time: formatRelative(instance.lastPlayedAt),
      })
    : m['app.instances.never_played']();
}
