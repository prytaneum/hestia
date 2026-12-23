import { cn } from 'cn';
import type { ComponentProps, ReactNode } from 'react';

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
import { SidebarProvider } from '@/components/ui/sidebar';

import { SideNav, type SideNavItem } from './side-nav';

export type SidebarDialogItem<Id extends string> = SideNavItem<Id>;

export function SidebarDialogRoot({
  open,
  onOpenChange,
  title,
  description,
  initialFocus,
  children,
}: {
  open: boolean;
  onOpenChange: ComponentProps<typeof Dialog>['onOpenChange'];
  title: string;
  description: string;
  initialFocus?: ComponentProps<typeof DialogContent>['initialFocus'];
  children: ReactNode;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        initialFocus={initialFocus}
        className="h-[min(640px,calc(100svh-4rem))] overflow-hidden p-0 sm:max-w-4xl"
      >
        <DialogTitle className="sr-only">{title}</DialogTitle>
        <DialogDescription className="sr-only">{description}</DialogDescription>
        <SidebarProvider className="min-h-0 items-stretch">
          {children}
        </SidebarProvider>
      </DialogContent>
    </Dialog>
  );
}

export function SidebarDialogMain({
  header,
  children,
}: {
  header: ReactNode;
  children: ReactNode;
}) {
  return (
    <main className="flex min-w-0 flex-1 flex-col">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b pr-12 pl-4">
        {header}
      </header>
      {children}
    </main>
  );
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
  scroll = true,
  children,
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  description: string;
  root: string;
  items: readonly Item[];
  active: Id;
  onSelect: (id: Id) => void;
  scroll?: boolean;
  children: (item: Item) => ReactNode;
}) {
  const current = items.find((item) => item.id === active) ?? items[0];

  return (
    <SidebarDialogRoot
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      title={title}
      description={description}
    >
      <SideNav items={items} active={current.id} onSelect={onSelect} />
      <SidebarDialogMain
        header={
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
        }
      >
        <div
          className={cn(
            'min-h-0 flex-1 p-6',
            scroll ? 'overflow-y-auto' : 'flex flex-col',
          )}
        >
          {children(current)}
        </div>
      </SidebarDialogMain>
    </SidebarDialogRoot>
  );
}
