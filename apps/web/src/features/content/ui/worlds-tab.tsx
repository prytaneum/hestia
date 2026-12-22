import {
  ArchiveIcon,
  CompassIcon,
  DatabaseIcon,
  FilePlusIcon,
  FolderOpenIcon,
  GlobeHemisphereWestIcon,
  PlayIcon,
  TrashIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import type { World } from '@/api/content';
import type { Instance, QuickPlay, QuickPlaySupport } from '@/api/instance';
import { dialogApi } from '@/api/native/dialog';
import { ActionMenu } from '@/components/action-menu';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { DropOverlay } from '@/components/drop-overlay';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemTitle,
} from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { VirtualList } from '@/components/virtual-list';
import { useFileDrop } from '@/hooks/use-file-drop';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { instanceHost } from '../model/host';
import { kindFilters } from '../model/kinds';
import { useImportFiles, useOpenContentFolder } from '../queries/files';
import { useBackupWorld, useRemoveWorld, useWorlds } from '../queries/worlds';
import { removeWorldStore, useRemoveWorldDialog } from '../store';
import { BrowseDialog } from './browse-dialog';
import { ContentMedia } from './content-media';
import { DatapacksDialog } from './worlds-datapacks-dialog';

const WORLDS = { kind: 'world' } as const;
const ROW_ESTIMATE = 52;

export function WorldsTab({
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
  const host = instanceHost(instance);
  const worlds = useWorlds(instance.id);
  const add = useImportFiles(host.store);
  const { ref: dropRef, drag } = useFileDrop<HTMLDivElement>({
    onDrop: (paths) => add.mutate(paths),
  });
  const openFolder = useOpenContentFolder(host.store);
  const [browsing, setBrowsing] = useState(false);
  const [datapacks, setDatapacks] = useState<string | null>(null);

  const pickArchive = async () => {
    const paths = await dialogApi.pickFiles(
      m['app.content.worlds.picker_title'](),
      kindFilters.world,
    );
    if (paths.length > 0) add.mutate(paths);
  };

  const actions = (
    <>
      <Button
        variant="outline"
        size="sm"
        disabled={add.isPending}
        onClick={pickArchive}
      >
        {add.isPending ? (
          <Spinner data-icon="inline-start" />
        ) : (
          <FilePlusIcon data-icon="inline-start" />
        )}
        {m['app.content.worlds.add']()}
      </Button>
      <Button size="sm" onClick={() => setBrowsing(true)}>
        <CompassIcon data-icon="inline-start" />
        {m['app.content.browse']()}
      </Button>
    </>
  );

  return (
    <div ref={dropRef} className="relative flex min-h-0 flex-1 flex-col gap-3">
      <DropOverlay
        active={drag !== null}
        title={m['app.content.drop.title']({ target: instance.name })}
        description={m['app.content.drop.description']({
          count: String(drag?.count ?? 0),
        })}
      />
      <div className="flex items-center justify-end gap-2">
        {support?.world === false && (
          <p className="mr-auto text-muted-foreground">
            {m['app.content.worlds.play_unsupported']()}
          </p>
        )}
        {actions}
        <Button
          variant="outline"
          size="icon-sm"
          aria-label={m['app.content.open_folder']()}
          title={m['app.content.open_folder']()}
          onClick={() => openFolder.mutate(WORLDS)}
        >
          <FolderOpenIcon />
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
            description={m['app.content.worlds.empty_description']()}
          />
        }
      >
        {(list) => (
          <VirtualList
            items={list}
            getKey={(world) => world.name}
            estimateSize={ROW_ESTIMATE}
            renderItem={(world) => (
              <WorldRow
                instanceId={instance.id}
                world={world}
                busy={busy}
                playable={support?.world ?? false}
                onPlay={() => play({ kind: 'world', name: world.name })}
                onDatapacks={() => setDatapacks(world.name)}
              />
            )}
          />
        )}
      </QueryState>
      <RemoveWorldDialog instanceId={instance.id} />
      <DatapacksDialog
        instance={instance}
        world={datapacks}
        onClose={() => setDatapacks(null)}
      />
      <BrowseDialog
        kinds={[WORLDS.kind]}
        section={browsing ? WORLDS.kind : null}
        onSectionChange={() => undefined}
        onClose={() => setBrowsing(false)}
        host={host}
      />
    </div>
  );
}

function WorldRow({
  instanceId,
  world,
  busy,
  playable,
  onPlay,
  onDatapacks,
}: {
  instanceId: string;
  world: World;
  busy: boolean;
  playable: boolean;
  onPlay: () => void;
  onDatapacks: () => void;
}) {
  const backup = useBackupWorld(instanceId);

  return (
    <Item size="sm">
      <ContentMedia src={world.icon} kind="world" />
      <ItemContent className="min-w-0">
        <ItemTitle>{world.name}</ItemTitle>
        <ItemDescription className="line-clamp-1">
          {world.lastPlayed
            ? m['app.content.worlds.last_played']({
                time: formatRelative(world.lastPlayed),
              })
            : m['app.content.worlds.never_played']()}
        </ItemDescription>
      </ItemContent>
      <ItemActions>
        {backup.isPending && <Spinner className="text-muted-foreground" />}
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
          {m['app.content.worlds.play']()}
        </Button>
        <ActionMenu
          actions={[
            {
              id: 'datapacks',
              label: m['app.content.worlds.datapacks'](),
              icon: DatabaseIcon,
              onSelect: onDatapacks,
            },
            {
              id: 'backup',
              label: m['app.content.worlds.backup'](),
              icon: ArchiveIcon,
              onSelect: () => backup.mutate(world.name),
              disabled: backup.isPending,
            },
            {
              id: 'delete',
              label: m['app.content.worlds.delete'](),
              icon: TrashIcon,
              onSelect: () => removeWorldStore.actions.open(world),
              disabled: busy,
              destructive: true,
            },
          ]}
        />
      </ItemActions>
    </Item>
  );
}

function RemoveWorldDialog({ instanceId }: { instanceId: string }) {
  const { isOpen, target, close } = useRemoveWorldDialog();
  const remove = useRemoveWorld(instanceId);

  return (
    <ConfirmDialog
      open={isOpen}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={m['app.content.worlds.remove_title']({ name: target?.name ?? '' })}
      description={m['app.content.worlds.remove_description']()}
      confirmLabel={m['app.content.worlds.delete']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() => {
        if (target) remove.mutate(target.name, { onSuccess: close });
      }}
    />
  );
}
