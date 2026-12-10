import { FileArchiveIcon, FileIcon, FolderIcon } from '@phosphor-icons/react';

import type { FileEntry } from '@/api';
import { Checkbox } from '@/components/ui/checkbox';
import { isArchive } from '@/features/servers/lib';
import { agoLabel, bytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import { FileMenu } from './menu';
import type { FileActions } from './use-file-actions';

function iconOf(entry: FileEntry) {
  if (entry.dir) return FolderIcon;
  return isArchive(entry.name) ? FileArchiveIcon : FileIcon;
}

export function FileRow({
  entry,
  onOpen,
  actions,
}: {
  entry: FileEntry;
  onOpen: () => void;
  actions: FileActions;
}) {
  const EntryIcon = iconOf(entry);
  const body = (
    <>
      <EntryIcon
        className={cn(
          'size-4 shrink-0',
          entry.dir ? 'text-ember' : 'text-muted-foreground',
        )}
      />
      <span className="min-w-0 flex-1 truncate text-left text-xs">
        {entry.name}
      </span>
      <span className="w-20 shrink-0 text-right font-mono text-[11px] text-muted-foreground">
        {entry.dir ? '' : bytes(entry.size)}
      </span>
      <span className="w-24 shrink-0 text-right font-mono text-[11px] text-muted-foreground">
        {agoLabel(entry.modifiedUnix)}
      </span>
    </>
  );

  if (actions.selected) {
    const checkId = `file-${entry.path}`;
    return (
      <label
        htmlFor={checkId}
        className="flex cursor-pointer items-center gap-3 px-3 py-2 transition-colors hover:bg-muted/60"
      >
        <Checkbox
          id={checkId}
          checked={actions.selected.has(entry.path)}
          onCheckedChange={() => actions.toggle(entry)}
        />
        {body}
      </label>
    );
  }

  return (
    <div className="flex items-center gap-1 pr-1.5 transition-colors hover:bg-muted/60">
      <button
        type="button"
        className="flex min-w-0 flex-1 items-center gap-3 py-2 pl-3 outline-none focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset"
        onClick={onOpen}
      >
        {body}
      </button>
      <FileMenu entry={entry} actions={actions} />
    </div>
  );
}
