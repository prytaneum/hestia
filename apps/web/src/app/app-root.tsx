import { Toaster } from '@/components/ui/sonner';
import { MoveScreen, useStorageInfo } from '@/features/storage';
import { ThemeSync, useActiveTheme } from '@/features/theme';

import { LiveSync } from './live-sync';
import { AppLayout } from './shell/app-layout';

export function AppRoot() {
  const { data, isPending } = useStorageInfo();
  const theme = useActiveTheme();

  return (
    <>
      <ThemeSync />
      <LiveSync />
      {isPending ? null : data?.relocation ? (
        <MoveScreen relocation={data.relocation} />
      ) : (
        <AppLayout />
      )}
      <Toaster position="bottom-right" theme={theme?.mode} />
    </>
  );
}
