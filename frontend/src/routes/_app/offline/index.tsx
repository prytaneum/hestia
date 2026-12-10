import { createFileRoute } from '@tanstack/react-router';

import { OfflinePage } from '@/features/offline';

export const Route = createFileRoute('/_app/offline/')({
  component: OfflinePage,
});
