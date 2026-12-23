import {
  ArchiveIcon,
  CaretDownIcon,
  CompassIcon,
  FolderPlusIcon,
  PackageIcon,
  PlugsConnectedIcon,
  PlusIcon,
} from '@phosphor-icons/react';

import { ActionItems } from '@/components/action-items';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

export function NewServerMenu({
  disabled,
  choosing,
  onCreate,
  onBrowsePacks,
  onImportPack,
  onImport,
  onRestore,
  onConnect,
}: {
  disabled: boolean;
  choosing: boolean;
  onCreate: () => void;
  onBrowsePacks: () => void;
  onImportPack: () => void;
  onImport: () => void;
  onRestore: () => void;
  onConnect: () => void;
}) {
  const more = m['app.servers.new_more']();

  return (
    <ButtonGroup>
      <Button disabled={disabled} onClick={onCreate}>
        <PlusIcon data-icon="inline-start" weight="bold" />
        {m['app.servers.new']()}
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              size="icon"
              aria-label={more}
              title={more}
              className="border-l border-primary-foreground/20"
            />
          }
        >
          <CaretDownIcon />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-52">
          <ActionItems
            item={DropdownMenuItem}
            separator={DropdownMenuSeparator}
            actions={[
              {
                id: 'browse',
                label: m['app.content.browse_modpacks'](),
                icon: CompassIcon,
                onSelect: onBrowsePacks,
                disabled,
              },
              {
                id: 'pack',
                label: m['app.content.pack.import'](),
                icon: PackageIcon,
                onSelect: onImportPack,
                disabled: disabled || choosing,
              },
              {
                id: 'import',
                label: m['app.servers.import.open'](),
                icon: FolderPlusIcon,
                onSelect: onImport,
                disabled,
              },
              {
                id: 'restore',
                label: m['app.servers.new_from_backup'](),
                icon: ArchiveIcon,
                onSelect: onRestore,
                disabled,
              },
              {
                id: 'connect',
                label: m['app.servers.connect_remote'](),
                icon: PlugsConnectedIcon,
                onSelect: onConnect,
              },
            ]}
          />
        </DropdownMenuContent>
      </DropdownMenu>
    </ButtonGroup>
  );
}
