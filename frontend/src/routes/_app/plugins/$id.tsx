import { createFileRoute } from '@tanstack/react-router';
import { PluginDetailPage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/$id')({
  component: RouteComponent,
});

function RouteComponent() {
  const { id } = Route.useParams();
  return <PluginDetailPage id={id} />;
}
