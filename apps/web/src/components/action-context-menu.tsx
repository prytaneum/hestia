import type { ReactElement } from 'react';

import { type Action, ActionItems } from '@/components/action-items';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuGroup,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';

export function ActionContextMenu({
  actions,
  title,
  children,
}: {
  actions: Action[];
  title?: string;
  children: ReactElement;
}) {
  return (
    <ContextMenu>
      <ContextMenuTrigger render={children} />
      <ContextMenuContent className="w-48">
        {title && (
          <ContextMenuGroup>
            <ContextMenuLabel>{title}</ContextMenuLabel>
          </ContextMenuGroup>
        )}
        <ActionItems
          actions={actions}
          item={ContextMenuItem}
          separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
}
