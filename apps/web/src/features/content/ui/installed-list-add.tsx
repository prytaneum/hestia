import {
  CaretDownIcon,
  FilePlusIcon,
  FolderOpenIcon,
  GlobeHemisphereWestIcon,
  PlusIcon,
} from '@phosphor-icons/react';

import type { Folder } from '@/api/content';
import { dialogApi, type FileFilter } from '@/api/native/dialog';
import { type Action, ActionItems } from '@/components/action-items';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

import type { ContentStore } from '../model/host';
import { kindFilters, kindLabel } from '../model/kinds';
import { useOpenContentFolder } from '../queries/files';

export function AddContentButton({
  store,
  folders,
  actions = [],
  disabled,
  onBrowse,
  onAddFiles,
}: {
  store: ContentStore;
  folders: Folder[];
  actions?: Action[];
  disabled?: boolean;
  onBrowse: () => void;
  onAddFiles: (paths: string[]) => void;
}) {
  const openFolder = useOpenContentFolder(store);
  const multiple = folders.length > 1;
  const pick = async (title: string, filters: FileFilter[]) => {
    const paths = await dialogApi.pickFiles(title, filters);
    if (paths.length > 0) onAddFiles(paths);
  };

  return (
    <ButtonGroup>
      <Button disabled={disabled} onClick={onBrowse}>
        <PlusIcon data-icon="inline-start" />
        {m['app.content.add_content']()}
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              size="icon"
              disabled={disabled}
              aria-label={m['app.content.add_options']()}
              title={m['app.content.add_options']()}
            />
          }
        >
          <CaretDownIcon />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-52">
          <DropdownMenuGroup>
            {folders.length > 0 && (
              <DropdownMenuItem
                onClick={() =>
                  pick(
                    m['app.content.files_picker_title'](),
                    folders.flatMap(({ kind }) => kindFilters[kind]),
                  )
                }
              >
                <FilePlusIcon />
                {m['app.content.add_files']()}
              </DropdownMenuItem>
            )}
            {store.worlds && (
              <DropdownMenuItem
                onClick={() =>
                  pick(
                    m['app.content.worlds.picker_title'](),
                    kindFilters.world,
                  )
                }
              >
                <GlobeHemisphereWestIcon />
                {m['app.content.worlds.add']()}
              </DropdownMenuItem>
            )}
          </DropdownMenuGroup>
          {actions.length > 0 && (
            <>
              <DropdownMenuSeparator />
              <DropdownMenuGroup>
                <ActionItems
                  actions={actions}
                  item={DropdownMenuItem}
                  separator={DropdownMenuSeparator}
                />
              </DropdownMenuGroup>
            </>
          )}
          {store.openFolder && (
            <>
              <DropdownMenuSeparator />
              <DropdownMenuGroup>
                {multiple && (
                  <DropdownMenuLabel>
                    {m['app.content.open_folder']()}
                  </DropdownMenuLabel>
                )}
                {folders.map((folder) => (
                  <DropdownMenuItem
                    key={folder.kind}
                    onClick={() => openFolder.mutate(folder)}
                  >
                    <FolderOpenIcon />
                    {multiple
                      ? kindLabel[folder.kind]()
                      : m['app.content.open_folder']()}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuGroup>
            </>
          )}
        </DropdownMenuContent>
      </DropdownMenu>
    </ButtonGroup>
  );
}
