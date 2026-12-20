import { Outlet } from '@tanstack/react-router';

import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { ActivityBar } from '@/features/activity';
import { SettingsDialog } from '@/features/settings';

import { AppHeader } from './app-header';
import { AppSidebar } from './app-sidebar';

export function AppLayout() {
  return (
    <TooltipProvider>
      <SidebarProvider className="h-svh overflow-hidden">
        <AppSidebar />
        <SidebarInset className="min-h-0 overflow-hidden">
          <AppHeader />
          <main className="min-h-0 flex-1 overflow-y-auto p-4">
            <Outlet />
          </main>
          <ActivityBar />
        </SidebarInset>
      </SidebarProvider>
      <SettingsDialog />
    </TooltipProvider>
  );
}
