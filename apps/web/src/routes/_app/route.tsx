import { createFileRoute } from '@tanstack/react-router';

import { AppLayout } from '@/components/app-shell/app-layout';
import { MoveScreen } from '@/features/storage/move-screen';
import { useStorageInfo } from '@/features/storage/queries';

export const Route = createFileRoute('/_app')({ component: AppRoot });

function AppRoot() {
  const { data, isPending } = useStorageInfo();
  if (isPending) return null;
  if (data?.relocation) return <MoveScreen relocation={data.relocation} />;
  return <AppLayout />;
}
