import { createFileRoute } from '@tanstack/react-router';

import { StorageSection } from '@/features/storage/storage-section';

export const Route = createFileRoute('/_app/settings')({
  component: SettingsPage,
});

function SettingsPage() {
  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-4">
      <StorageSection />
    </div>
  );
}
