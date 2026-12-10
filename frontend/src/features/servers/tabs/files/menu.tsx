import {
  ArchiveIcon,
  CopyIcon,
  DotsThreeIcon,
  FileArchiveIcon,
  FolderOpenIcon,
  PencilSimpleIcon,
  TrashIcon,
} from '@phosphor-icons/react';

import type { FileEntry } from '@/api';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { isArchive } from '@/features/servers/lib';
import { m } from '@/paraglide/messages.js';
import type { FileActions } from './use-file-actions';

export function FileMenu({
  entry,
  actions,
}: {
  entry: FileEntry;
  actions: FileActions;
}) {
  const { busy } = actions;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={m['server.files.actions_for']({ name: entry.name })}
          >
            <DotsThreeIcon weight="bold" className="size-4" />
          </Button>
        }
      />
      <DropdownMenuContent align="end" className="w-44">
        <DropdownMenuItem onClick={() => actions.askRename(entry)}>
          <PencilSimpleIcon />
          {m['server.files.action.rename']()}
        </DropdownMenuItem>
        <DropdownMenuItem onClick={() => actions.askMove(entry)}>
          <FolderOpenIcon />
          {m['server.files.action.move']()}
        </DropdownMenuItem>
        <DropdownMenuItem
          disabled={busy}
          onClick={() => actions.duplicate(entry)}
        >
          <CopyIcon />
          {m['server.files.action.duplicate']()}
        </DropdownMenuItem>
        {!entry.dir && isArchive(entry.name) ? (
          <DropdownMenuItem
            disabled={busy}
            onClick={() => actions.unpack(entry)}
          >
            <FileArchiveIcon />
            {m['server.files.action.extract']()}
          </DropdownMenuItem>
        ) : (
          <DropdownMenuItem
            disabled={busy}
            onClick={() => actions.askCompress([entry.path], entry.name)}
          >
            <ArchiveIcon />
            {m['server.files.action.compress']()}
          </DropdownMenuItem>
        )}
        <DropdownMenuSeparator />
        <DropdownMenuItem
          variant="destructive"
          onClick={() => actions.askRemove([entry.path])}
        >
          <TrashIcon />
          {m['app.action.delete']()}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
