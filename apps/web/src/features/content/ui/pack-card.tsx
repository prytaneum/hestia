import {
  ArrowCircleUpIcon,
  ArrowClockwiseIcon,
  ArrowSquareOutIcon,
  CopyIcon,
  LinkBreakIcon,
  PackageIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import { SideCard } from '@/components/detail/side-card';
import { ErrorText } from '@/components/error-text';
import { Thumbnail } from '@/components/thumbnail';
import { Button } from '@/components/ui/button';
import { useCopy } from '@/hooks/use-copy';
import { m } from '@/paraglide/messages.js';

interface UnlinkAction {
  mutate: (input: undefined, options?: { onSuccess?: () => void }) => void;
  isPending: boolean;
  error: unknown;
}

interface BlockedFile {
  name: string;
  url: string;
}

interface PackCardProps {
  pack: {
    name: string;
    version: string;
    iconUrl: string | null;
    versionId: string | null;
    blocked: BlockedFile[];
  };
  update: { id: string; version: string } | null;
  busy: boolean;
  onApply: (versionId: string) => void;
  applying?: boolean;
  applyError?: unknown;
  unlink: UnlinkAction;
}

export function PackCard({
  pack,
  update,
  busy,
  onApply,
  applying = false,
  applyError,
  unlink,
}: PackCardProps) {
  const [unlinking, setUnlinking] = useState(false);

  return (
    <SideCard title={m['app.content.pack.title']()}>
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
              {m['app.content.pack.version']({ version: pack.version })}
            </div>
          </div>
        </div>
        {pack.versionId &&
          (update ? (
            <Button
              size="sm"
              disabled={busy || applying}
              onClick={() => onApply(update.id)}
            >
              <ArrowCircleUpIcon data-icon="inline-start" />
              <span className="truncate">
                {m['app.content.pack.update_available']({
                  version: update.version,
                })}
              </span>
            </Button>
          ) : (
            <Button
              variant="outline"
              size="sm"
              disabled={busy || applying}
              onClick={() => pack.versionId && onApply(pack.versionId)}
            >
              <ArrowClockwiseIcon data-icon="inline-start" />
              {m['app.content.pack.reinstall']()}
            </Button>
          ))}
        <ErrorText error={applyError} />
        {pack.blocked.length > 0 && <BlockedFiles files={pack.blocked} />}
        <Button
          variant="ghost"
          size="sm"
          className="self-start text-muted-foreground"
          disabled={busy || unlink.isPending}
          onClick={() => setUnlinking(true)}
        >
          <LinkBreakIcon data-icon="inline-start" />
          {m['app.content.pack.unlink']()}
        </Button>
      </div>
      <ConfirmDialog
        open={unlinking}
        onOpenChange={setUnlinking}
        title={m['app.content.pack.unlink_title']({ name: pack.name })}
        description={m['app.content.pack.unlink_description']()}
        confirmLabel={m['app.content.pack.unlink']()}
        pending={unlink.isPending}
        error={unlink.error}
        onConfirm={() =>
          unlink.mutate(undefined, { onSuccess: () => setUnlinking(false) })
        }
      />
    </SideCard>
  );
}

function BlockedFiles({ files }: { files: BlockedFile[] }) {
  const { copy } = useCopy();
  return (
    <div className="flex flex-col gap-2 border-t border-border pt-3">
      <div className="text-xs font-medium text-warning">
        {m['app.content.pack.blocked_title']()}
      </div>
      <p className="text-xs text-muted-foreground">
        {m['app.content.pack.blocked_description']()}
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
                aria-label={m['app.content.pack.open_download']()}
                title={m['app.content.pack.open_download']()}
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
