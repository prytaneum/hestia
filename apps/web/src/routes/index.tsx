import { createFileRoute } from '@tanstack/react-router';

import { LibraryPage } from '@/features/library';

export const Route = createFileRoute('/')({
  staticData: { hidesActivityBar: true },
  component: LibraryPage,
});
