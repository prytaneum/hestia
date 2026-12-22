import { createFileRoute } from '@tanstack/react-router';

import {
  ServerCrumb,
  ServerDetailPage,
  serverTabParam,
} from '@/features/servers';

interface ServerSearch {
  tab?: string;
}

export const Route = createFileRoute('/servers/$remote/$serverId')({
  staticData: { crumb: ServerCrumb },
  validateSearch: (search: Record<string, unknown>): ServerSearch => ({
    tab: serverTabParam(search.tab),
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const { remote, serverId } = Route.useParams();
  const { tab = 'overview' } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <ServerDetailPage
      key={`${remote}/${serverId}`}
      server={{ remote, id: serverId }}
      tab={tab}
      onTabChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, tab: serverTabParam(next) }),
          replace: true,
        })
      }
    />
  );
}
