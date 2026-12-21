import {
  ArrowSquareInIcon,
  CaretDownIcon,
  CompassIcon,
  PackageIcon,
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

export function NewInstanceMenu({
  importing,
  onCreate,
  onBrowsePacks,
  onImportPack,
  onImportLauncher,
}: {
  importing: boolean;
  onCreate: () => void;
  onBrowsePacks: () => void;
  onImportPack: () => void;
  onImportLauncher: () => void;
}) {
  const more = m['app.instances.new_more']();

  return (
    <ButtonGroup>
      <Button onClick={onCreate}>
        <PlusIcon data-icon="inline-start" weight="bold" />
        {m['app.instances.new']()}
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
        <DropdownMenuContent align="end" className="w-56">
          <ActionItems
            item={DropdownMenuItem}
            separator={DropdownMenuSeparator}
            actions={[
              {
                id: 'browse',
                label: m['app.content.browse_modpacks'](),
                icon: CompassIcon,
                onSelect: onBrowsePacks,
              },
              {
                id: 'pack',
                label: m['app.instances.pack.import'](),
                icon: PackageIcon,
                onSelect: onImportPack,
                disabled: importing,
              },
              {
                id: 'launcher',
                label: m['app.instances.import.open'](),
                icon: ArrowSquareInIcon,
                onSelect: onImportLauncher,
              },
            ]}
          />
        </DropdownMenuContent>
      </DropdownMenu>
    </ButtonGroup>
  );
}
