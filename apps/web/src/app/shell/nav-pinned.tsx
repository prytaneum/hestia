import { PlusIcon } from '@phosphor-icons/react';

import {
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupLabel,
} from '@/components/ui/sidebar';
import { m } from '@/paraglide/messages.js';

export function NavPinned() {
  return (
    <SidebarGroup className="group-data-[collapsible=icon]:hidden">
      <SidebarGroupLabel>{m['app.pinned.title']()}</SidebarGroupLabel>
      <SidebarGroupAction title={m['app.pinned.add']()} disabled>
        <PlusIcon />
        <span className="sr-only">{m['app.pinned.add']()}</span>
      </SidebarGroupAction>
      <p className="px-2 py-1.5 text-[11px] text-muted-foreground/70">
        {m['app.pinned.empty']()}
      </p>
    </SidebarGroup>
  );
}
