import { createFileRoute } from '@tanstack/react-router';
import { RepositoriesPage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/repositories')({
  component: RepositoriesPage,
});
