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
import { m } from '@/paraglide/messages.js';

import { settingsNav } from './settings-nav';
import { useSettingsDialog } from './use-settings-dialog';

export function SettingsDialog() {
  const { section, open, close } = useSettingsDialog();
  const current =
    settingsNav.find((item) => item.id === section) ?? settingsNav[0];
  const Content = current.content;

  return (
    <Dialog
      open={section !== undefined}
      onOpenChange={(next) => {
        if (!next) close();
      }}
    >
      <DialogContent className="h-[min(640px,calc(100svh-4rem))] overflow-hidden p-0 sm:max-w-4xl">
        <DialogTitle className="sr-only">{m['app.nav.settings']()}</DialogTitle>
        <DialogDescription className="sr-only">
          {m['app.settings.description']()}
        </DialogDescription>
        <SidebarProvider className="min-h-0 items-stretch">
          <Sidebar collapsible="none" className="w-52 border-r">
            <SidebarContent>
              <SidebarGroup>
                <SidebarGroupContent>
                  <SidebarMenu>
                    {settingsNav.map((item) => {
                      const Icon = item.icon;
                      const Badge = item.badge;
                      const active = item.id === current.id;
                      return (
                        <SidebarMenuItem key={item.id}>
                          <SidebarMenuButton
                            isActive={active}
                            onClick={() => open(item.id)}
                          >
                            <Icon weight={active ? 'fill' : 'regular'} />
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
              <Breadcrumb>
                <BreadcrumbList>
                  <BreadcrumbItem>{m['app.nav.settings']()}</BreadcrumbItem>
                  <BreadcrumbSeparator />
                  <BreadcrumbItem>
                    <BreadcrumbPage>{current.label()}</BreadcrumbPage>
                  </BreadcrumbItem>
                </BreadcrumbList>
              </Breadcrumb>
            </header>
            <div className="min-h-0 flex-1 overflow-y-auto p-6">
              <Content />
            </div>
          </main>
        </SidebarProvider>
      </DialogContent>
    </Dialog>
  );
}
