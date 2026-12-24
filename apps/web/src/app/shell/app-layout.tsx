import { Outlet, useMatches } from '@tanstack/react-router';

import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { ActivityBar } from '@/features/activity';
import { KeyDialog } from '@/features/content';
import { SettingsDialog } from '@/features/settings';

import { AppHeader } from './app-header';
import { AppSidebar } from './app-sidebar';

export function AppLayout() {
  const hidesActivityBar = useMatches({
    select: (matches) =>
      matches.some((match) => match.staticData.hidesActivityBar),
  });

  return (
    <TooltipProvider>
      <SidebarProvider className="h-svh overflow-hidden">
        <AppSidebar />
        <SidebarInset className="min-h-0 overflow-hidden">
          <AppHeader />
          <main className="min-h-0 flex-1 overflow-y-auto p-4">
            <Outlet />
          </main>
          {!hidesActivityBar && <ActivityBar />}
        </SidebarInset>
      </SidebarProvider>
      <SettingsDialog />
      <KeyDialog />
    </TooltipProvider>
  );
}
