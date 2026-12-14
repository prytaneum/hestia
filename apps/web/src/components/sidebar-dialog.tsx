import type { Icon } from '@phosphor-icons/react';
import type { ComponentType, ReactNode } from 'react';

import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from '@/components/ui/dialog';
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
} from '@/components/ui/sidebar';

export interface SidebarDialogItem<Id extends string> {
  id: Id;
  label: () => string;
  icon: Icon;
  badge?: ComponentType;
}

export function sidebarItems<Id extends string, Item>(
  ids: readonly Id[],
  items: Record<Id, Item>,
): (Item & { id: Id })[] {
  return ids.map((id) => ({ ...items[id], id }));
}

export function SidebarDialog<
  Id extends string,
  Item extends SidebarDialogItem<Id>,
>({
  open,
  onClose,
  title,
  description,
  root,
  items,
  active,
  onSelect,
  children,
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  description: string;
  root: string;
  items: Item[];
  active: Id;
  onSelect: (id: Id) => void;
  children: (item: Item) => ReactNode;
}) {
  const current = items.find((item) => item.id === active) ?? items[0];

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <DialogContent className="h-[min(640px,calc(100svh-4rem))] overflow-hidden p-0 sm:max-w-4xl">
        <DialogTitle className="sr-only">{title}</DialogTitle>
        <DialogDescription className="sr-only">{description}</DialogDescription>
        <SidebarProvider className="min-h-0 items-stretch">
          <Sidebar collapsible="none" className="w-52 border-r">
            <SidebarContent>
              <SidebarGroup>
                <SidebarGroupContent>
                  <SidebarMenu>
                    {items.map((item) => {
                      const ItemIcon = item.icon;
                      const Badge = item.badge;
                      const selected = item.id === current.id;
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
          <main className="flex min-w-0 flex-1 flex-col">
            <header className="flex h-12 shrink-0 items-center border-b px-4">
              <Breadcrumb className="min-w-0">
                <BreadcrumbList className="flex-nowrap">
                  <BreadcrumbItem className="min-w-0">
                    <span className="truncate">{root}</span>
                  </BreadcrumbItem>
                  <BreadcrumbSeparator />
                  <BreadcrumbItem>
                    <BreadcrumbPage>{current.label()}</BreadcrumbPage>
                  </BreadcrumbItem>
                </BreadcrumbList>
              </Breadcrumb>
            </header>
            <div className="min-h-0 flex-1 overflow-y-auto p-6">
              {children(current)}
            </div>
          </main>
        </SidebarProvider>
      </DialogContent>
    </Dialog>
  );
}
