import { createFileRoute } from '@tanstack/react-router';
import { UpdatesPage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/updates')({
  component: UpdatesPage,
});
