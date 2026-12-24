import {
  ArrowCircleUpIcon,
  ArrowRightIcon,
  ArrowSquareOutIcon,
  FolderOpenIcon,
} from '@phosphor-icons/react';

import type { Action } from '@/components/action-items';
import type { ListRowProps } from '@/components/list/sectioned-list';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import type { ContentHost } from '../model/host';
import { type FileItem, pendingUpdates } from '../model/list';
import {
  useInstallContent,
  useToggleContent,
  useTrackContent,
} from '../queries/files';
import { useProviderName } from '../queries/providers';
import { ContentRow } from './installed-list-row';
import { SourcePicker } from './installed-list-source';

export interface SharedActions {
  title: string;
  actions: Action[];
}

export function FileRow({
  host,
  item,
  row,
  shared,
  updating,
  locked,
  remove,
}: {
  host: ContentHost;
  item: FileItem;
  row: ListRowProps;
  shared: SharedActions | undefined;
  updating: boolean;
  locked: boolean;
  remove: Action;
}) {
  const { file, update } = item;
  const { folder, source, path, name, enabled } = file;
  const { showFile } = host;
  const providerName = useProviderName(host.store.catalog);
  const toggle = useToggleContent(host.store, folder);
  const track = useTrackContent(host.store, folder);
  const install = useInstallContent(host.store);
  const actions: Action[] = [
    ...(source?.url
      ? [
          {
            id: 'open',
            label: m['app.content.open_on']({
              provider: providerName(source.provider),
            }),
            icon: ArrowSquareOutIcon,
            href: source.url,
          },
        ]
      : []),
    ...(showFile && path
      ? [
          {
            id: 'show',
            label: m['app.content.show_file'](),
            icon: FolderOpenIcon,
            onSelect: () => showFile(path),
          },
        ]
      : []),
    remove,
  ];
  const [pending] = pendingUpdates([item]);

  return (
    <ContentRow
      row={row}
      kind={folder.kind}
      iconUrl={source?.iconUrl}
      name={name}
      muted={!enabled}
      detail={
        source && (
          <>
            <span className="truncate" title={source.version}>
              {source.version}
            </span>
            {update && (
              <>
                <ArrowRightIcon className="size-3 shrink-0" />
                <span
                  className="truncate text-foreground"
                  title={update.version}
                >
                  {update.version}
                </span>
              </>
            )}
          </>
        )
      }
      source={
        source ? (
          <SourcePicker
            source={source}
            sources={file.sources}
            nameOf={providerName}
            disabled={track.isPending}
            onChange={(provider) => track.mutate({ file, provider })}
          />
        ) : (
          <span className="truncate">{m['app.content.local']()}</span>
        )
      }
      title={shared?.title}
      actions={shared?.actions ?? actions}
    >
      <span className="grid size-7 shrink-0 place-items-center">
        {install.isPending || (updating && update) ? (
          <Spinner className="text-muted-foreground" />
        ) : (
          update &&
          pending && (
            <Button
              variant="ghost"
              size="icon-sm"
              disabled={locked}
              aria-label={m['app.content.update_to']({
                version: update.version,
              })}
              title={m['app.content.update_to']({ version: update.version })}
              onClick={() =>
                install.mutate({ ...pending, title: name, update: true })
              }
            >
              <ArrowCircleUpIcon />
            </Button>
          )
        )}
      </span>
      <Switch
        size="sm"
        checked={enabled}
        disabled={locked}
        aria-label={m['app.content.toggle']({ name })}
        onCheckedChange={(next) => toggle.mutate({ file, enabled: next })}
      />
    </ContentRow>
  );
}
