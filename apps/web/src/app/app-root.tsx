import { MoveScreen, useStorageInfo } from '@/features/storage';
import { ThemeSync } from '@/features/theme';

import { LiveSync } from './live-sync';
import { AppLayout } from './shell/app-layout';

export function AppRoot() {
  const { data, isPending } = useStorageInfo();

  return (
    <>
      <ThemeSync />
      <LiveSync />
      {isPending ? null : data?.relocation ? (
        <MoveScreen relocation={data.relocation} />
      ) : (
        <AppLayout />
      )}
    </>
  );
}
