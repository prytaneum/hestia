import {
  HardDrivesIcon,
  PencilSimpleIcon,
  PlayIcon,
  PlusIcon,
  TrashIcon,
} from '@phosphor-icons/react';

import type { Instance, QuickPlay, QuickPlaySupport } from '@/api/instance';
import type { SavedServer } from '@/api/multiplayer';
import { ActionMenu } from '@/components/action-menu';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { VirtualList } from '@/components/virtual-list';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { useRemoveServer, useServers } from '../queries/servers';
import { editStore, removeStore, useRemoveDialog } from '../store';
import { SavedServerIcon } from './saved-server-icon';
import { ServerDialog } from './servers-dialog';

const ROW_ESTIMATE = 52;

export function ServersTab({
  instance,
  busy,
  support,
  play,
}: {
  instance: Instance;
  busy: boolean;
  support: QuickPlaySupport | undefined;
  play: (target: QuickPlay) => void;
}) {
  const servers = useServers(instance.id);

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex items-center gap-2">
        {support?.server === false && (
          <p className="text-muted-foreground">
            {m['app.multiplayer.unsupported']()}
          </p>
        )}
        <Button
          size="sm"
          className="ml-auto"
          disabled={busy}
          onClick={() => editStore.actions.open(null)}
        >
          <PlusIcon data-icon="inline-start" weight="bold" />
          {m['app.multiplayer.add']()}
        </Button>
      </div>
      <QueryState
        query={servers}
        pending={<Skeleton className="h-40" />}
        empty={
          <EmptyState
            className="flex-1"
            icon={<HardDrivesIcon />}
            title={m['app.multiplayer.empty_title']()}
            description={m['app.multiplayer.empty_description']()}
          />
        }
      >
        {(list) => (
          <VirtualList
            items={list}
            getKey={(server) => server.address}
            estimateSize={ROW_ESTIMATE}
            renderItem={(server) => (
              <ServerRow
                server={server}
                busy={busy}
                playable={support?.server ?? false}
                onPlay={() => play({ kind: 'server', address: server.address })}
              />
            )}
          />
        )}
      </QueryState>
      <ServerDialog instanceId={instance.id} />
      <RemoveServerDialog instanceId={instance.id} />
    </div>
  );
}

function ServerRow({
  server,
  busy,
  playable,
  onPlay,
}: {
  server: SavedServer;
  busy: boolean;
  playable: boolean;
  onPlay: () => void;
}) {
  return (
    <Item size="sm">
      <ItemMedia variant="image">
        <SavedServerIcon src={server.icon} />
      </ItemMedia>
      <ItemContent className="min-w-0">
        <ItemTitle>{server.name || server.address}</ItemTitle>
        <ItemDescription className="line-clamp-1">
          <span className="font-mono text-[11px]">{server.address}</span>
          {' · '}
          {server.lastJoined
            ? m['app.multiplayer.last_joined']({
                time: formatRelative(server.lastJoined),
              })
            : m['app.multiplayer.never_joined']()}
        </ItemDescription>
      </ItemContent>
      <ItemActions>
        <Button
          variant="outline"
          size="sm"
          disabled={busy || !playable}
          onClick={onPlay}
        >
          <PlayIcon
            data-icon="inline-start"
            weight="fill"
            className="text-ember"
          />
          {m['app.multiplayer.join']()}
        </Button>
        <ActionMenu
          actions={[
            {
              id: 'edit',
              label: m['app.action.edit'](),
              icon: PencilSimpleIcon,
              onSelect: () => editStore.actions.open(server),
              disabled: busy,
            },
            {
              id: 'remove',
              label: m['app.action.remove'](),
              icon: TrashIcon,
              onSelect: () => removeStore.actions.open(server),
              disabled: busy,
              destructive: true,
            },
          ]}
        />
      </ItemActions>
    </Item>
  );
}

function RemoveServerDialog({ instanceId }: { instanceId: string }) {
  const { isOpen, target, close } = useRemoveDialog();
  const remove = useRemoveServer(instanceId);

  return (
    <ConfirmDialog
      open={isOpen}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={m['app.multiplayer.remove_title']({ name: target?.name ?? '' })}
      description={m['app.multiplayer.remove_description']()}
      confirmLabel={m['app.action.remove']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() => {
        if (target) remove.mutate(target, { onSuccess: close });
      }}
    />
  );
}
