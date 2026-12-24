import { DotsThreeIcon } from '@phosphor-icons/react';

import { type Action, ActionItems } from '@/components/action-items';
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
import { m } from '@/paraglide/messages.js';

export function ActionMenu({
  actions,
  title,
  variant = 'ghost',
  onOpen,
}: {
  actions: Action[];
  title?: string;
  variant?: 'ghost' | 'outline';
  onOpen?: () => void;
}) {
  const label = m['app.action.more']();

  return (
    <DropdownMenu onOpenChange={(open) => open && onOpen?.()}>
      <DropdownMenuTrigger
        render={
          <Button
            variant={variant}
            size={variant === 'outline' ? 'icon' : 'icon-sm'}
            aria-label={label}
            title={label}
          />
        }
      >
        <DotsThreeIcon weight="bold" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-48">
        {title && (
          <DropdownMenuGroup>
            <DropdownMenuLabel>{title}</DropdownMenuLabel>
          </DropdownMenuGroup>
        )}
        <ActionItems
          actions={actions}
          item={DropdownMenuItem}
          separator={DropdownMenuSeparator}
        />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
