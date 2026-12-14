import { MoveScreen, useStorageInfo } from '@/features/storage';

import { LiveSync } from './live-sync';
import { AppLayout } from './shell/app-layout';

export function AppRoot() {
  const { data, isPending } = useStorageInfo();

  return (
    <>
      <LiveSync />
      {isPending ? null : data?.relocation ? (
        <MoveScreen relocation={data.relocation} />
      ) : (
        <AppLayout />
      )}
    </>
  );
}
