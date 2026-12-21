import { createFileRoute } from '@tanstack/react-router';

import type { LoaderKind } from '@/api/instance';
import { VIEWS, type View } from '@/components/collection/view';
import {
  DEFAULT_SORT,
  type InstanceSort,
  InstancesPage,
  sortParam,
} from '@/features/instances';
import { enumParam } from '@/lib/search-param';

interface InstancesSearch {
  view?: View;
  sort?: InstanceSort;
  loader?: LoaderKind;
}

const viewParam = enumParam(VIEWS, 'grid');

export const Route = createFileRoute('/instances/')({
  validateSearch: (search: Record<string, unknown>): InstancesSearch => ({
    view: viewParam(search.view),
    sort: sortParam(search.sort),
    loader: typeof search.loader === 'string' ? search.loader : undefined,
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const { view = 'grid', sort = DEFAULT_SORT, loader } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <InstancesPage
      view={view}
      sort={sort}
      loader={loader}
      onViewChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, view: viewParam(next) }),
          replace: true,
        })
      }
      onSortChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, sort: sortParam(next) }),
          replace: true,
        })
      }
      onLoaderChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, loader: next }),
          replace: true,
        })
      }
    />
  );
}
