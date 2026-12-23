import {
  CheckCircleIcon,
  DownloadSimpleIcon,
  FilePlusIcon,
  GlobeHemisphereWestIcon,
  TrashIcon,
} from '@phosphor-icons/react';

import { dialogApi } from '@/api/native/dialog';
import type { Server, ServerWorld } from '@/api/server';
import { ActionMenu } from '@/components/action-menu';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { DropOverlay } from '@/components/drop-overlay';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Thumbnail } from '@/components/thumbnail';
import { Badge } from '@/components/ui/badge';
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
import { Spinner } from '@/components/ui/spinner';
import { VirtualList } from '@/components/virtual-list';
import { kindFilters } from '@/features/content';
import { useFileDrop } from '@/hooks/use-file-drop';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { fileName } from '../model/files';
import { isBusy } from '../model/status';
import {
  useAddWorlds,
  useDownloadWorld,
  useRemoveServerWorld,
  useServerWorlds,
  useSwitchWorld,
} from '../queries/worlds';
import type { ServerTabProps } from '../registry';
import { removeWorldStore, useRemoveWorldDialog } from '../store';
import { RemoteOffline } from './remote-offline';

const ROW_ESTIMATE = 52;

export function ServerWorldsTab({ server, remote }: ServerTabProps) {
  const online = remote.state === 'connected';
  const locked = isBusy(server.status);
  const worlds = useServerWorlds(server, online);
  const { add, isPending } = useAddWorlds(server);
  const { ref, drag } = useFileDrop<HTMLDivElement>({
    onDrop: (paths) => {
      const archives = paths.filter((path) =>
        path.toLowerCase().endsWith('.zip'),
      );
      if (archives.length > 0) add(archives);
    },
    disabled: !online || locked || isPending,
  });

  const pickArchive = async () => {
    const paths = await dialogApi.pickFiles(
      m['app.content.worlds.picker_title'](),
      kindFilters.world,
    );
    if (paths.length > 0) add(paths);
  };

  if (!online) return <RemoteOffline remote={remote} />;

  return (
    <div ref={ref} className="relative flex min-h-0 flex-1 flex-col gap-3">
      <DropOverlay
        active={drag !== null}
        title={m['app.servers.worlds.drop_title']({ target: server.name })}
        description={m['app.servers.worlds.drop_description']()}
      />
      <div className="flex items-center gap-2">
        {locked && (
          <p className="text-xs text-muted-foreground">
            {m['app.servers.worlds.locked']()}
          </p>
        )}
        <Button
          variant="outline"
          size="sm"
          className="ml-auto"
          disabled={locked || isPending}
          onClick={pickArchive}
        >
          {isPending ? (
            <Spinner data-icon="inline-start" />
          ) : (
            <FilePlusIcon data-icon="inline-start" />
          )}
          {m['app.content.worlds.add']()}
        </Button>
      </div>
      <QueryState
        query={worlds}
        pending={<Skeleton className="h-40" />}
        empty={
          <EmptyState
            className="flex-1"
            icon={<GlobeHemisphereWestIcon />}
            title={m['app.content.worlds.empty_title']()}
            description={m['app.servers.worlds.empty_description']()}
          />
        }
      >
        {(list) => (
          <VirtualList
            items={list}
            getKey={(world) => world.name}
            estimateSize={ROW_ESTIMATE}
            renderItem={(world) => (
              <WorldRow server={server} world={world} locked={locked} />
            )}
          />
        )}
      </QueryState>
      <RemoveWorldDialog server={server} />
    </div>
  );
}

function WorldRow({
  server,
  world,
  locked,
}: {
  server: Server;
  world: ServerWorld;
  locked: boolean;
}) {
  const activate = useSwitchWorld(server);
  const download = useDownloadWorld(server);

  const save = async () => {
    const target = await dialogApi.saveFile(
      m['app.servers.worlds.download_title'](),
      `${fileName(world.name)}.zip`,
      kindFilters.world,
    );
    if (target) download.mutate({ world: world.name, target });
  };

  return (
    <Item size="sm">
      <ItemMedia variant="image">
        <Thumbnail icon={GlobeHemisphereWestIcon} size="full" />
      </ItemMedia>
      <ItemContent className="min-w-0">
        <ItemTitle>
          {world.name}
          {world.active && (
            <Badge variant="secondary">
              {m['app.servers.worlds.active']()}
            </Badge>
          )}
        </ItemTitle>
        <ItemDescription className="line-clamp-1">
          {world.lastPlayed
            ? m['app.content.worlds.last_played']({
                time: formatRelative(world.lastPlayed),
              })
            : m['app.content.worlds.never_played']()}
        </ItemDescription>
      </ItemContent>
      <ItemActions>
        {download.isPending && <Spinner className="text-muted-foreground" />}
        {!world.active && (
          <Button
            variant="outline"
            size="sm"
            disabled={locked || activate.isPending}
            onClick={() => activate.mutate(world.name)}
          >
            <CheckCircleIcon data-icon="inline-start" />
            {m['app.servers.worlds.use']()}
          </Button>
        )}
        <ActionMenu
          actions={[
            {
              id: 'download',
              label: m['app.servers.worlds.download'](),
              icon: DownloadSimpleIcon,
              onSelect: save,
              disabled: locked || download.isPending,
            },
            {
              id: 'delete',
              label: m['app.servers.action.delete'](),
              icon: TrashIcon,
              onSelect: () => removeWorldStore.actions.open(world),
              disabled: locked,
              destructive: true,
            },
          ]}
        />
      </ItemActions>
    </Item>
  );
}

function RemoveWorldDialog({ server }: { server: Server }) {
  const { isOpen, target, close } = useRemoveWorldDialog();
  const remove = useRemoveServerWorld(server);

  return (
    <ConfirmDialog
      open={isOpen}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={m['app.servers.worlds.remove_title']({ name: target?.name ?? '' })}
      description={
        target?.active
          ? m['app.servers.worlds.remove_active_description']()
          : m['app.servers.worlds.remove_description']()
      }
      confirmLabel={m['app.servers.action.delete']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() => {
        if (target) remove.mutate(target.name, { onSuccess: close });
      }}
    />
  );
}
