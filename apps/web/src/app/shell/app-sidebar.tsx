import { Link } from '@tanstack/react-router';

import { Logo } from '@/components/logo';
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/components/ui/sidebar';
import { m } from '@/paraglide/messages.js';

import { navGroups } from './nav';
import { NavAccount } from './nav-account';
import { NavLinks } from './nav-links';
import { NavPinned } from './nav-pinned';
import { NavSettings } from './nav-settings';

export function AppSidebar() {
  return (
    <Sidebar collapsible="icon">
      <SidebarHeader className="h-14 justify-center" data-tauri-drag-region>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="lg" render={<Link to="/" />}>
              <span className="grid size-8 shrink-0 place-items-center bg-sidebar-accent ring-1 ring-sidebar-border">
                <Logo className="size-6!" />
              </span>
              <span className="grid flex-1 leading-tight">
                <span className="truncate text-sm font-semibold">Hestia</span>
                <span className="truncate text-[11px] text-muted-foreground">
                  {m['app.tagline']()}
                </span>
              </span>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>

      <SidebarContent>
        {navGroups.map((group) => (
          <SidebarGroup key={group.label()}>
            <SidebarGroupLabel>{group.label()}</SidebarGroupLabel>
            <NavLinks items={group.items} />
          </SidebarGroup>
        ))}
        <NavPinned />
        <SidebarGroup className="mt-auto">
          <NavSettings />
        </SidebarGroup>
      </SidebarContent>

      <SidebarFooter>
        <NavAccount />
      </SidebarFooter>
    </Sidebar>
  );
}
