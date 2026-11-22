import { createFileRoute } from '@tanstack/react-router';
import { PluginsPage } from '@/features/plugins/manager';

export const Route = createFileRoute('/_app/plugins/')({
  component: PluginsPage,
});
