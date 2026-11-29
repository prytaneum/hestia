import { createFileRoute } from '@tanstack/react-router';
import { ListingDetailPage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/catalogue/$repository/$id')(
  {
    component: RouteComponent,
  },
);

function RouteComponent() {
  const { repository, id } = Route.useParams();
  return <ListingDetailPage repository={repository} id={id} />;
}
