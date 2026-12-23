import { ClipboardTextIcon, XIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

import type { Action } from '@/components/action-items';
import { Button } from '@/components/ui/button';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import type { FileNode } from '../model/file-tree';
import type { UploadStatus } from '../model/file-workspace';

export function FilesStatus({
  compact,
  total,
  chosen,
  actions,
  upload,
  onStopUpload,
  cut,
  pasteFolder,
  canPaste,
  onPaste,
  onClearCut,
  onClearSelection,
}: {
  compact: boolean;
  total: number;
  chosen: FileNode[];
  actions: Action[];
  upload: UploadStatus | null;
  onStopUpload: () => void;
  cut: string[] | null;
  pasteFolder: string;
  canPaste: boolean;
  onPaste: () => void;
  onClearCut: () => void;
  onClearSelection: () => void;
}) {
  if (compact && !upload && !cut && chosen.length < 2) return null;

  return (
    <div
      className={cn(
        'flex h-9 shrink-0 items-center gap-1 text-muted-foreground tabular-nums',
        compact ? 'border-t border-border px-4' : 'px-2',
      )}
    >
      {upload ? (
        <UploadProgress upload={upload} onStop={onStopUpload} />
      ) : cut ? (
        <>
          <span className="mr-2 text-foreground">
            {m['app.servers.files.cut_count']({ count: cut.length })}
          </span>
          <Button
            variant="outline"
            size="sm"
            disabled={!canPaste}
            onClick={onPaste}
          >
            <ClipboardTextIcon data-icon="inline-start" />
            {m['app.servers.files.paste_into']({ folder: pasteFolder })}
          </Button>
          <DismissButton
            label={m['app.action.cancel']()}
            onClick={onClearCut}
          />
        </>
      ) : chosen.length > 0 ? (
        <>
          <span className="mr-2 text-foreground" aria-live="polite">
            {selectionLabel(chosen)}
          </span>
          {actions.map(
            ({
              id,
              label,
              icon: ActionIcon,
              onSelect,
              disabled,
              destructive,
            }) => (
              <Button
                key={id}
                variant="ghost"
                size="sm"
                disabled={disabled}
                className={cn(
                  destructive && 'text-destructive hover:text-destructive',
                )}
                onClick={onSelect}
              >
                <ActionIcon data-icon="inline-start" />
                {label}
              </Button>
            ),
          )}
          <DismissButton
            label={m['app.servers.files.clear_selection']()}
            onClick={onClearSelection}
          />
        </>
      ) : (
        <span>{m['app.servers.files.items']({ count: total })}</span>
      )}
    </div>
  );
}

function selectionLabel(chosen: FileNode[]): string {
  const [first] = chosen;
  const label =
    chosen.length === 1
      ? first.name
      : m['app.servers.files.selected']({ count: String(chosen.length) });
  if (chosen.some(({ directory }) => directory)) return label;
  const size = chosen.reduce((sum, file) => sum + file.size, 0);
  return `${label} · ${formatBytes(size)}`;
}

function DismissButton({
  label,
  onClick,
}: {
  label: string;
  onClick: () => void;
}) {
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      className="ml-auto"
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <XIcon />
    </Button>
  );
}

function UploadProgress({
  upload: { name, done, total, stopping },
  onStop,
}: {
  upload: UploadStatus;
  onStop: () => void;
}) {
  const label = m['app.servers.files.uploading']({
    done: String(done + 1),
    total: String(total),
  });
  const stopLabel = m['app.servers.files.stop_upload']();

  return (
    <>
      <span className="shrink-0 text-foreground">{label}</span>
      <span className="ml-2 max-w-60 truncate">{name}</span>
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={total}
        aria-valuenow={done}
        className="mx-3 h-0.5 min-w-16 flex-1 overflow-hidden bg-muted"
      >
        {total > 1 ? (
          <div
            className="h-full bg-ember transition-[width] duration-200"
            style={{ width: `${((done + 0.5) / total) * 100}%` }}
          />
        ) : (
          <div className="progress-sweep h-full bg-ember" />
        )}
      </div>
      {total > 1 && (
        <Button
          variant="ghost"
          size="icon-sm"
          disabled={stopping}
          aria-label={stopLabel}
          title={stopLabel}
          onClick={onStop}
        >
          <XIcon />
        </Button>
      )}
    </>
  );
}
