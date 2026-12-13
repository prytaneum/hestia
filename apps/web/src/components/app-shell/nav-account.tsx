import { UserIcon } from '@phosphor-icons/react';

import {
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/components/ui/sidebar';
import { m } from '@/paraglide/messages.js';

export function NavAccount() {
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <SidebarMenuButton size="lg" tooltip={m['app.account.not_signed_in']()}>
          <span className="grid size-8 shrink-0 place-items-center bg-sidebar-accent text-muted-foreground ring-1 ring-sidebar-border">
            <UserIcon />
          </span>
          <span className="grid flex-1 leading-tight">
            <span className="truncate font-medium">
              {m['app.account.sign_in']()}
            </span>
            <span className="truncate text-[11px] text-muted-foreground">
              {m['app.account.not_signed_in']()}
            </span>
          </span>
        </SidebarMenuButton>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}
