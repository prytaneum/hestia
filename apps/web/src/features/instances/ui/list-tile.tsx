import { Link } from '@tanstack/react-router';
import { cn } from 'cn';

import type { Instance, InstanceStatus } from '@/api/instance';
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

  return (
    <InstanceContextMenu instance={instance}>
      <div
        className={cn(
          'group relative flex flex-col overflow-hidden border bg-card transition-colors has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring',
          status?.state === 'running'
            ? 'border-ember'
            : 'border-border hover:border-ember/40',
        )}
      >
        <div className="relative w-full shrink-0 border-b border-border">
          <InstanceIcon
            instance={instance}
            size="full"
            className="bg-muted/40 ring-0 transition-[filter] group-hover:brightness-90"
          />
          <LaunchBar
            status={status}
            className="absolute inset-x-0 bottom-0 h-7"
          />
        </div>

        <div className="w-full min-w-0 p-3 pt-2.5">
          <InstanceLink instance={instance} />
          <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
            {`${loader} · ${instance.gameVersion}`}
          </span>
          <span className="mt-0.5 block truncate text-[11px] text-muted-foreground">
            {playedLabel(instance)}
          </span>
        </div>

        {!isPreparing(status) && (
          <>
            {status && (
              <div className="absolute top-2 left-2">
                <StatusBadge status={status} overlay />
              </div>
            )}
            <div className="pointer-events-none absolute inset-x-0 top-0 z-10 aspect-square opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-within:opacity-100 has-aria-expanded:opacity-100">
              <div className="absolute right-3 bottom-3 grid *:pointer-events-auto">
                <LaunchControl
                  instance={instance}
                  status={status}
                  size="square"
                />
              </div>
            </div>
          </>
        )}
      </div>
    </InstanceContextMenu>
  );
}

export function InstanceRow({ instance, status }: ItemProps) {
  const loader = useLoaderName(instance.loader);

  return (
    <InstanceContextMenu instance={instance}>
      <div className="group relative flex items-center gap-3 overflow-hidden px-3 py-2.5 transition-colors hover:bg-muted/40 has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring has-[a:focus-visible]:ring-inset">
        <div className="shrink-0">
          <InstanceIcon instance={instance} size="lg" />
        </div>

        <div className="min-w-0 flex-1">
          <InstanceLink instance={instance} />
          <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
            {`${loader} · ${instance.gameVersion} · ${playedLabel(instance)}`}
          </span>
        </div>

        {status && <StatusBadge status={status} />}

        <div className="relative z-10">
          <LaunchControl instance={instance} status={status} size="sm" />
        </div>
      </div>
    </InstanceContextMenu>
  );
}

function InstanceLink({ instance }: { instance: Instance }) {
  return (
    <Link
      to="/instances/$instanceId"
      params={{ instanceId: instance.id }}
      className="block truncate text-sm font-semibold outline-none after:absolute after:inset-0"
    >
      {instance.name}
    </Link>
  );
}

function playedLabel(instance: Instance) {
  return instance.lastPlayedAt
    ? m['app.instances.last_played']({
        time: formatRelative(instance.lastPlayedAt),
      })
    : m['app.instances.never_played']();
}
