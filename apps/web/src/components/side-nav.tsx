import type { Icon } from '@phosphor-icons/react';
import { cn } from 'cn';
import type { ComponentType, ReactNode } from 'react';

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
  collapsed = false,
  className,
  children,
}: {
  items: readonly Item[];
  active: Id;
  onSelect: (id: Id) => void;
  collapsed?: boolean;
  className?: string;
  children?: ReactNode;
}) {
  return (
    <Sidebar
      collapsible="none"
      className={cn(
        'shrink-0 border-r transition-[width] duration-150 ease-out motion-reduce:transition-none',
        collapsed ? 'w-[calc(3rem+1px)]' : 'w-52',
        className,
      )}
    >
      <SidebarContent className={cn(children != null && 'flex-none')}>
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
                      title={collapsed ? item.label() : undefined}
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
      {children}
    </Sidebar>
  );
}
