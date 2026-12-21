import {
  ArrowCircleUpIcon,
  ArrowClockwiseIcon,
  ArrowSquareOutIcon,
  CopyIcon,
  LinkBreakIcon,
  PackageIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import type { Blocked } from '@/api/instance';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { SideCard } from '@/components/detail/side-card';
import { ErrorText } from '@/components/error-text';
import { Thumbnail } from '@/components/thumbnail';
import { Button } from '@/components/ui/button';
import { useCopy } from '@/hooks/use-copy';
import { m } from '@/paraglide/messages.js';

import {
  usePack,
  usePackUpdate,
  useUnlinkPack,
  useUpdatePack,
} from '../queries/packs';

export function PackCard({ id, busy }: { id: string; busy: boolean }) {
  const pack = usePack(id).data;
  const linked = Boolean(pack?.versionId);
  const update = usePackUpdate(id, linked).data;
  const apply = useUpdatePack(id);
  const unlink = useUnlinkPack(id);
  const [unlinking, setUnlinking] = useState(false);

  if (!pack) return null;

  return (
    <SideCard title={m['app.instances.pack.title']()}>
      <div className="flex flex-col gap-3">
        <div className="flex items-center gap-3">
          {pack.iconUrl ? (
            <img
              src={pack.iconUrl}
              alt=""
              className="size-9 shrink-0 object-cover ring-1 ring-border"
            />
          ) : (
            <Thumbnail icon={PackageIcon} />
          )}
          <div className="min-w-0">
            <div className="truncate text-sm font-medium">{pack.name}</div>
            <div className="truncate text-xs text-muted-foreground">
              {m['app.instances.pack.version']({ version: pack.version })}
            </div>
          </div>
        </div>
        {linked &&
          (update ? (
            <Button
              size="sm"
              disabled={busy || apply.isPending}
              onClick={() => apply.mutate(update.id)}
            >
              <ArrowCircleUpIcon data-icon="inline-start" />
              {m['app.instances.pack.update_available']({
                version: update.number,
              })}
            </Button>
          ) : (
            <Button
              variant="outline"
              size="sm"
              disabled={busy || apply.isPending || !pack.versionId}
              onClick={() => pack.versionId && apply.mutate(pack.versionId)}
            >
              <ArrowClockwiseIcon data-icon="inline-start" />
              {m['app.instances.pack.reinstall']()}
            </Button>
          ))}
        <ErrorText error={apply.error} />
        {pack.blocked.length > 0 && <BlockedFiles files={pack.blocked} />}
        <Button
          variant="ghost"
          size="sm"
          className="self-start text-muted-foreground"
          disabled={busy || unlink.isPending}
          onClick={() => setUnlinking(true)}
        >
          <LinkBreakIcon data-icon="inline-start" />
          {m['app.instances.pack.unlink']()}
        </Button>
      </div>
      <ConfirmDialog
        open={unlinking}
        onOpenChange={setUnlinking}
        title={m['app.instances.pack.unlink_title']({ name: pack.name })}
        description={m['app.instances.pack.unlink_description']()}
        confirmLabel={m['app.instances.pack.unlink']()}
        pending={unlink.isPending}
        error={unlink.error}
        onConfirm={() =>
          unlink.mutate(undefined, { onSuccess: () => setUnlinking(false) })
        }
      />
    </SideCard>
  );
}

function BlockedFiles({ files }: { files: Blocked[] }) {
  const { copy } = useCopy();
  return (
    <div className="flex flex-col gap-2 border-t border-border pt-3">
      <div className="text-xs font-medium text-warning">
        {m['app.instances.pack.blocked_title']()}
      </div>
      <p className="text-xs text-muted-foreground">
        {m['app.instances.pack.blocked_description']()}
      </p>
      <ul className="flex flex-col gap-1">
        {files.map((file) => (
          <li key={file.url || file.name} className="flex items-center gap-2">
            <span className="min-w-0 flex-1 truncate text-xs">{file.name}</span>
            {file.url && (
              <Button
                variant="ghost"
                size="icon-xs"
                nativeButton={false}
                aria-label={m['app.instances.pack.open_download']()}
                title={m['app.instances.pack.open_download']()}
                render={
                  <a
                    href={file.url}
                    target="_blank"
                    rel="noopener noreferrer"
                  />
                }
              >
                <ArrowSquareOutIcon />
              </Button>
            )}
            {file.url && (
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={m['app.action.copy_path']()}
                title={file.url}
                onClick={() => copy(file.url)}
              >
                <CopyIcon />
              </Button>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
