import {
  ArrowCircleUpIcon,
  ArrowSquareOutIcon,
  DotsThreeIcon,
  TrashIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';
import { useState } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import { ErrorText } from '@/components/error-text';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemFooter,
  ItemTitle,
} from '@/components/ui/item';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import type { AvailableUpdate, ContentHost } from '../model/host';
import { kindSingular, providerLabel } from '../model/kinds';
import {
  type InstalledFile,
  useInstallContent,
  useRemoveContent,
  useToggleContent,
} from '../queries/files';
import { ContentMedia } from './content-media';

export function ContentRow({
  host,
  file,
  selected,
  onSelect,
  showKind,
  update,
  locked,
}: {
  host: ContentHost;
  file: InstalledFile;
  selected: boolean;
  onSelect: (checked: boolean) => void;
  showKind: boolean;
  update: AvailableUpdate | undefined;
  locked: boolean;
}) {
  const { folder, source } = file;
  const toggle = useToggleContent(host.store, folder);
  const remove = useRemoveContent(host.store, folder);
  const install = useInstallContent(host.store);
  const [confirming, setConfirming] = useState(false);

  return (
    <Item size="sm" className={cn(selected && 'bg-muted/50')}>
      <Checkbox
        checked={selected}
        disabled={locked}
        aria-label={m['app.content.select']({ name: file.name })}
        onCheckedChange={onSelect}
      />
      <div
        className={cn(
          'flex min-w-0 flex-1 items-center gap-2.5',
          !file.enabled && 'opacity-50 grayscale',
        )}
      >
        <ContentMedia src={source?.iconUrl} kind={folder.kind} />
        <ItemContent className="min-w-0">
          <ItemTitle>{file.name}</ItemTitle>
          <ItemDescription className="line-clamp-1">
            {source
              ? `${source.version} · ${file.fileName}`
              : `${m['app.content.local']()} · ${file.fileName}`}
          </ItemDescription>
        </ItemContent>
      </div>
      <ItemActions>
        {showKind && (
          <Badge variant="outline">{kindSingular[folder.kind]()}</Badge>
        )}
        {update && (
          <Button
            variant="secondary"
            size="xs"
            disabled={locked || install.isPending}
            title={m['app.content.update_to']({ version: update.version })}
            onClick={() =>
              install.mutate({
                folder,
                request: {
                  provider: update.provider,
                  projectId: update.projectId,
                  versionId: update.versionId,
                },
                title: file.name,
                update: true,
              })
            }
          >
            {install.isPending ? (
              <Spinner data-icon="inline-start" />
            ) : (
              <ArrowCircleUpIcon data-icon="inline-start" />
            )}
            {m['app.content.update']()}
          </Button>
        )}
        <Switch
          size="sm"
          checked={file.enabled}
          disabled={locked}
          aria-label={m['app.content.toggle']({ name: file.name })}
          onCheckedChange={(enabled) => toggle.mutate({ file, enabled })}
        />
        <DropdownMenu>
          <DropdownMenuTrigger
            render={
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={m['app.action.more']()}
                title={m['app.action.more']()}
              />
            }
          >
            <DotsThreeIcon weight="bold" />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-48">
            {source && (
              <>
                <DropdownMenuGroup>
                  <DropdownMenuItem
                    render={
                      <a
                        href={source.url}
                        target="_blank"
                        rel="noopener noreferrer"
                      />
                    }
                  >
                    <ArrowSquareOutIcon />
                    {m['app.content.open_on']({
                      provider: providerLabel[source.provider](),
                    })}
                  </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
              </>
            )}
            <DropdownMenuGroup>
              <DropdownMenuItem
                variant="destructive"
                disabled={locked}
                onClick={() => setConfirming(true)}
              >
                <TrashIcon />
                {m['app.content.remove']()}
              </DropdownMenuItem>
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      </ItemActions>
      {toggle.error && (
        <ItemFooter>
          <ErrorText error={toggle.error} />
        </ItemFooter>
      )}
      <ConfirmDialog
        open={confirming}
        onOpenChange={setConfirming}
        title={m['app.content.remove_title']({ name: file.name })}
        description={m['app.content.remove_description']({
          target: host.name,
        })}
        confirmLabel={m['app.content.remove']()}
        pending={remove.isPending}
        error={remove.error}
        onConfirm={() =>
          remove.mutate(file, {
            onSuccess: () => setConfirming(false),
          })
        }
      />
    </Item>
  );
}
