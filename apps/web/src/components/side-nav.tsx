import type { Icon } from '@phosphor-icons/react';
import { cn } from 'cn';
import type { ComponentType } from 'react';

import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/components/ui/sidebar';

export interface SideNavItem<Id extends string> {
  id: Id;
  label: () => string;
  icon: Icon;
  badge?: ComponentType;
}

export function SideNav<Id extends string, Item extends SideNavItem<Id>>({
  items,
  active,
  onSelect,
  className,
}: {
  items: readonly Item[];
  active: Id;
  onSelect: (id: Id) => void;
  className?: string;
}) {
  return (
    <Sidebar collapsible="none" className={cn('w-52 border-r', className)}>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              {items.map((item) => {
                const ItemIcon = item.icon;
                const Badge = item.badge;
                const selected = item.id === active;
                return (
                  <SidebarMenuItem key={item.id}>
                    <SidebarMenuButton
                      isActive={selected}
                      onClick={() => onSelect(item.id)}
                    >
                      <ItemIcon weight={selected ? 'fill' : 'regular'} />
                      <span>{item.label()}</span>
                    </SidebarMenuButton>
                    {Badge && <Badge />}
                  </SidebarMenuItem>
                );
              })}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
    </Sidebar>
  );
}
