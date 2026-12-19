import { createFileRoute } from '@tanstack/react-router';

import {
  InstanceCrumb,
  InstanceDetailPage,
  tabParam,
} from '@/features/instances';

interface InstanceSearch {
  tab?: string;
}

export const Route = createFileRoute('/instances/$instanceId')({
  staticData: { crumb: InstanceCrumb },
  validateSearch: (search: Record<string, unknown>): InstanceSearch => ({
    tab: tabParam(search.tab),
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const { instanceId } = Route.useParams();
  const { tab = 'overview' } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <InstanceDetailPage
      key={instanceId}
      id={instanceId}
      tab={tab}
      onTabChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, tab: tabParam(next) }),
          replace: true,
        })
      }
    />
  );
}
