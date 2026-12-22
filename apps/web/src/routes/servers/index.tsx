import { createFileRoute } from '@tanstack/react-router';

import { VIEWS, type View } from '@/components/collection/view';
import {
  DEFAULT_SERVER_SORT,
  type ServerSort,
  ServersPage,
  serverSortParam,
} from '@/features/servers';
import { enumParam } from '@/lib/search-param';

interface ServersSearch {
  view?: View;
  sort?: ServerSort;
  software?: string;
}

const viewParam = enumParam(VIEWS, 'grid');

export const Route = createFileRoute('/servers/')({
  validateSearch: (search: Record<string, unknown>): ServersSearch => ({
    view: viewParam(search.view),
    sort: serverSortParam(search.sort),
    software: typeof search.software === 'string' ? search.software : undefined,
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const {
    view = 'grid',
    sort = DEFAULT_SERVER_SORT,
    software,
  } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <ServersPage
      view={view}
      sort={sort}
      software={software}
      onViewChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, view: viewParam(next) }),
          replace: true,
        })
      }
      onSortChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, sort: serverSortParam(next) }),
          replace: true,
        })
      }
      onSoftwareChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, software: next }),
          replace: true,
        })
      }
    />
  );
}
