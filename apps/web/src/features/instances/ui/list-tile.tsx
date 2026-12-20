import { CubeIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { cn } from 'cn';

import type { Instance, InstanceStatus } from '@/api/instance';
import type { View } from '@/components/collection/view';
import { Thumbnail } from '@/components/thumbnail';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { useLoaderName } from '../queries/catalog';
import { InstanceContextMenu } from './instance-actions';
import { LaunchControl } from './launch-control';
import { StatusBadge } from './status-badge';

export function InstanceTile({
  instance,
  status,
  view,
}: {
  instance: Instance;
  status: InstanceStatus | undefined;
  view: View;
}) {
  const grid = view === 'grid';
  const loader = useLoaderName(instance.loader);
  const meta = `${loader} · ${instance.gameVersion}`;
  const played = instance.lastPlayedAt
    ? m['app.instances.last_played']({
        time: formatRelative(instance.lastPlayedAt),
      })
    : m['app.instances.never_played']();

  return (
    <InstanceContextMenu instance={instance}>
      <div
        className={cn(
          'group relative flex overflow-hidden has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring',
          grid
            ? 'flex-col border border-border bg-card transition-colors hover:border-ember/40'
            : 'items-center gap-3 px-3 py-2.5 transition-colors hover:bg-muted/40 has-[a:focus-visible]:ring-inset',
        )}
      >
        <div
          className={cn('shrink-0', grid && 'w-full border-b border-border')}
        >
          <Thumbnail
            icon={CubeIcon}
            size={grid ? 'full' : 'lg'}
            className={cn(
              grid &&
                'bg-muted/40 ring-0 transition-[filter] group-hover:brightness-90',
            )}
          />
        </div>

        <div className={cn('min-w-0', grid ? 'w-full p-3 pt-2.5' : 'flex-1')}>
          <Link
            to="/instances/$instanceId"
            params={{ instanceId: instance.id }}
            className="block truncate text-sm font-semibold outline-none after:absolute after:inset-0"
          >
            {instance.name}
          </Link>
          <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
            {grid ? meta : `${meta} · ${played}`}
          </span>
        </div>

        {status && (
          <div className={cn(grid && 'absolute top-2 left-2')}>
            <StatusBadge status={status} overlay={grid} />
          </div>
        )}

        <div
          className={cn(
            'z-10',
            grid
              ? 'pointer-events-none absolute inset-x-0 top-0 aspect-square opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-within:opacity-100 has-aria-expanded:opacity-100'
              : 'relative',
          )}
        >
          <div
            className={cn(
              '*:pointer-events-auto',
              grid && 'absolute right-3 bottom-3 grid',
            )}
          >
            <LaunchControl
              instance={instance}
              status={status}
              size={grid ? 'square' : 'sm'}
            />
          </div>
        </div>
      </div>
    </InstanceContextMenu>
  );
}
