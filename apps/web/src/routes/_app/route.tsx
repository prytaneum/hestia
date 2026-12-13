import { createFileRoute } from '@tanstack/react-router';

import { AppLayout } from '@/components/app-shell/app-layout';
import {
  isSettingsSection,
  type SettingsSectionId,
} from '@/features/settings/section-id';
import { MoveScreen } from '@/features/storage/move-screen';
import { useStorageInfo } from '@/features/storage/queries';

interface AppSearch {
  settings?: SettingsSectionId;
}

export const Route = createFileRoute('/_app')({
  validateSearch: (search: Record<string, unknown>): AppSearch =>
    isSettingsSection(search.settings) ? { settings: search.settings } : {},
  component: AppRoot,
});

function AppRoot() {
  const { data, isPending } = useStorageInfo();
  if (isPending) return null;
  if (data?.relocation) return <MoveScreen relocation={data.relocation} />;
  return <AppLayout />;
}
