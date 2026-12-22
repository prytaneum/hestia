import {
  CaretDownIcon,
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
  onCreate,
  onConnect,
}: {
  disabled: boolean;
  onCreate: () => void;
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
