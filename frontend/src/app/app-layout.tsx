import { Outlet, useLocation } from '@tanstack/react-router';

import { FileDropOverlay } from '@/app/file-drop-overlay';
import { LaunchBar, useLaunchBar } from '@/app/launch-bar';
import { OfflineOverlay } from '@/app/offline-overlay';
import { PlayBar } from '@/app/play-bar';
import { Sidebar } from '@/app/sidebar';
import { StatusBar } from '@/app/status-bar';
import { TopNav } from '@/app/top-nav';
import { SearchProvider } from '@/components/layout/search-context';
import { TourProvider } from '@/features/onboarding';
import { WelcomeDialog } from '@/features/onboarding/welcome';
import { OwnerGuard, PluginFrames, PluginSurface } from '@/features/plugins';

export function AppLayout() {
  const { pathname } = useLocation();
  const launch = useLaunchBar();

  return (
    <SearchProvider>
      <TourProvider>
        <PluginFrames>
          <div className="flex h-screen w-screen flex-col overflow-hidden bg-background text-foreground">
            <TopNav />

            <div className="flex min-h-0 flex-1">
              <Sidebar />

              <div className="flex min-w-0 flex-1 flex-col">
                <main className="flex-1 overflow-y-auto">
                  <Outlet />
                </main>
                {launch ? (
                  <LaunchBar {...launch} />
                ) : (
                  pathname === '/' && <PlayBar />
                )}
                <StatusBar />
              </div>
            </div>
          </div>
          <WelcomeDialog />
          <FileDropOverlay />
          <OfflineOverlay />
          <PluginSurface />
          <OwnerGuard />
        </PluginFrames>
      </TourProvider>
    </SearchProvider>
  );
}
