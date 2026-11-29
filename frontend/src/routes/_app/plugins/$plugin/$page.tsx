import { createFileRoute } from '@tanstack/react-router';
import { ContributedPage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/$plugin/$page')({
  component: RouteComponent,
});

function RouteComponent() {
  const { plugin, page } = Route.useParams();
  return <ContributedPage plugin={plugin} page={page} />;
}
