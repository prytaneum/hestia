import {
  DotsThreeIcon,
  PencilSimpleIcon,
  TrashIcon,
} from '@phosphor-icons/react';

import type { Skin } from '@/api/skins';
import { ActionItems } from '@/components/action-items';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

import { skinDialogStore } from '../store';

export function LibraryMenu({ skin }: { skin: Skin }) {
  const { open } = skinDialogStore.actions;
  const label = m['app.action.more']();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            title={label}
          />
        }
      >
        <DotsThreeIcon weight="bold" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        <ActionItems
          actions={[
            {
              id: 'edit',
              label: m['app.action.edit'](),
              icon: PencilSimpleIcon,
              onSelect: () => open({ kind: 'edit', skin }),
            },
            {
              id: 'remove',
              label: m['app.action.remove'](),
              icon: TrashIcon,
              onSelect: () => open({ kind: 'remove', skin }),
              disabled: skin.equipped,
              destructive: true,
            },
          ]}
          item={DropdownMenuItem}
          separator={DropdownMenuSeparator}
        />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
