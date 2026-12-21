import {
  CaretDownIcon,
  FilePlusIcon,
  FolderOpenIcon,
  PlusIcon,
} from '@phosphor-icons/react';

import type { Folder } from '@/api/content';
import { dialogApi } from '@/api/native/dialog';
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

import { kindFilters, kindLabel } from '../model/kinds';
import { useOpenContentFolder } from '../queries/files';

export function AddContentButton({
  instanceId,
  folders,
  onBrowse,
  onAddFiles,
}: {
  instanceId: string;
  folders: Folder[];
  onBrowse: () => void;
  onAddFiles: (paths: string[]) => void;
}) {
  const openFolder = useOpenContentFolder(instanceId);
  const multiple = folders.length > 1;
  const pickFiles = async () => {
    const paths = await dialogApi.pickFiles(
      m['app.content.files_picker_title'](),
      folders.flatMap((folder) => kindFilters[folder.kind]),
    );
    if (paths.length > 0) onAddFiles(paths);
  };

  return (
    <ButtonGroup>
      <Button size="sm" onClick={onBrowse}>
        <PlusIcon data-icon="inline-start" weight="bold" />
        {m['app.content.add_content']()}
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              size="icon-sm"
              aria-label={m['app.content.add_options']()}
              title={m['app.content.add_options']()}
            />
          }
        >
          <CaretDownIcon />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-52">
          <DropdownMenuGroup>
            <DropdownMenuItem onClick={pickFiles}>
              <FilePlusIcon />
              {m['app.content.add_files']()}
            </DropdownMenuItem>
          </DropdownMenuGroup>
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
        </DropdownMenuContent>
      </DropdownMenu>
    </ButtonGroup>
  );
}
