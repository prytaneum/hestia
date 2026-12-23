import {
  FilePlusIcon,
  FolderPlusIcon,
  MagnifyingGlassIcon,
  PlusIcon,
  UploadSimpleIcon,
  XIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';
import type { RefObject } from 'react';

import type { Action } from '@/components/action-items';
import { ActionItems } from '@/components/action-items';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { m } from '@/paraglide/messages.js';

export function addActions({
  onUpload,
  onNewFile,
  onNewFolder,
  uploading,
}: {
  onUpload: () => void;
  onNewFile: () => void;
  onNewFolder: () => void;
  uploading: boolean;
}): Action[] {
  return [
    {
      id: 'upload',
      label: m['app.servers.files.upload'](),
      icon: UploadSimpleIcon,
      onSelect: onUpload,
      disabled: uploading,
    },
    {
      id: 'new-file',
      label: m['app.servers.files.new_file'](),
      icon: FilePlusIcon,
      onSelect: onNewFile,
    },
    {
      id: 'new-folder',
      label: m['app.servers.files.new_folder'](),
      icon: FolderPlusIcon,
      onSelect: onNewFolder,
    },
  ];
}

export function FilesToolbar({
  compact,
  folder,
  actions,
  search,
  onSearch,
  onSearchDone,
  searchRef,
}: {
  compact: boolean;
  folder: string;
  actions: Action[];
  search: string | null;
  onSearch: (search: string | null) => void;
  onSearchDone: () => void;
  searchRef: RefObject<HTMLInputElement | null>;
}) {
  const searching = search !== null;
  const searchLabel = m['app.servers.files.search']();
  const closeLabel = m['app.servers.files.search_close']();
  const addLabel = m['app.servers.files.add']();

  return (
    <div
      className={cn(
        'flex h-9 shrink-0 items-center gap-1 pr-2',
        compact ? 'pl-4' : 'pl-2',
      )}
    >
      {!(compact && searching) && (
        <span className="mr-auto truncate font-medium">
          {m['app.servers.files.root']()}
        </span>
      )}
      {searching ? (
        <div className={compact ? 'relative min-w-0 flex-1' : 'relative w-60'}>
          <MagnifyingGlassIcon className="-translate-y-1/2 absolute top-1/2 left-1.5 size-3.5 text-muted-foreground" />
          <Input
            ref={searchRef}
            autoFocus
            aria-label={searchLabel}
            placeholder={searchLabel}
            value={search}
            className="h-7 border-x-0 border-t-0 border-ember px-7 focus-visible:border-ember focus-visible:ring-0 dark:bg-transparent"
            onChange={(event) => onSearch(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Escape') {
                onSearch(null);
                onSearchDone();
              } else if (event.key === 'Enter' || event.key === 'ArrowDown') {
                event.preventDefault();
                onSearchDone();
              }
            }}
          />
          <Button
            variant="ghost"
            size="icon-xs"
            className="absolute top-0.5 right-0 text-muted-foreground"
            aria-label={closeLabel}
            title={closeLabel}
            onClick={() => {
              onSearch(null);
              onSearchDone();
            }}
          >
            <XIcon />
          </Button>
        </div>
      ) : (
        <Button
          variant="ghost"
          size="icon-sm"
          className="text-muted-foreground"
          aria-label={searchLabel}
          title={`${searchLabel} (Ctrl+F)`}
          onClick={() => onSearch('')}
        >
          <MagnifyingGlassIcon />
        </Button>
      )}
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              variant={compact ? 'ghost' : 'outline'}
              size={compact ? 'icon-sm' : 'sm'}
              className={compact ? 'text-muted-foreground' : undefined}
              aria-label={addLabel}
              title={compact ? addLabel : undefined}
            />
          }
        >
          <PlusIcon data-icon={compact ? undefined : 'inline-start'} />
          {!compact && addLabel}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-52">
          <DropdownMenuGroup>
            <DropdownMenuLabel className="truncate">
              {m['app.servers.files.add_to']({ folder })}
            </DropdownMenuLabel>
            <ActionItems
              actions={actions}
              item={DropdownMenuItem}
              separator={DropdownMenuSeparator}
            />
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
