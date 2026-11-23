import { createFileRoute } from '@tanstack/react-router';
import { PluginDetailPage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/installed/$id')({
  component: RouteComponent,
});

function RouteComponent() {
  const { id } = Route.useParams();
  return <PluginDetailPage id={id} />;
}
