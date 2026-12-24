import { DownloadSimpleIcon } from '@phosphor-icons/react';

import { dialogApi } from '@/api/native/dialog';
import type { Action } from '@/components/action-items';
import type { ListRowProps } from '@/components/list/sectioned-list';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { fileNameOf } from '../model/file-name';
import type { ContentHost, WorldStore } from '../model/host';
import { kindFilters } from '../model/kinds';
import type { WorldItem } from '../model/list';
import { useDownloadWorld, useSwitchWorld } from '../queries/saved-worlds';
import type { SharedActions } from './installed-list-file';
import { ContentRow } from './installed-list-row';

export function SavedWorldRow({
  host,
  worlds,
  item: { world },
  row,
  shared,
  locked,
  remove,
}: {
  host: ContentHost;
  worlds: WorldStore;
  item: WorldItem;
  row: ListRowProps;
  shared: SharedActions | undefined;
  locked: boolean;
  remove: Action;
}) {
  const activate = useSwitchWorld(host, worlds);
  const download = useDownloadWorld(worlds);

  const save = async () => {
    const target = await dialogApi.saveFile(
      m['app.content.worlds.download_title'](),
      `${fileNameOf(world.name)}.zip`,
      kindFilters.world,
    );
    if (target) download.mutate({ world: world.name, target });
  };

  return (
    <ContentRow
      row={row}
      kind="world"
      name={world.name}
      detail={
        <span className="truncate">
          {world.lastPlayed
            ? m['app.content.worlds.last_played']({
                time: formatRelative(world.lastPlayed),
              })
            : m['app.content.worlds.never_played']()}
        </span>
      }
      title={shared?.title}
      actions={
        shared?.actions ?? [
          {
            id: 'download',
            label: m['app.content.worlds.download'](),
            icon: DownloadSimpleIcon,
            onSelect: save,
            disabled: locked || download.isPending,
          },
          remove,
        ]
      }
    >
      {download.isPending && <Spinner className="text-muted-foreground" />}
      {world.active ? (
        <Badge variant="secondary">{m['app.content.worlds.active']()}</Badge>
      ) : (
        <Button
          variant="outline"
          size="xs"
          disabled={locked || activate.isPending}
          onClick={() => activate.mutate(world.name)}
        >
          {m['app.content.worlds.use']()}
        </Button>
      )}
    </ContentRow>
  );
}
