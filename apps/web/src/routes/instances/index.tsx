import { createFileRoute } from '@tanstack/react-router';

import type { LoaderKind } from '@/api/instance';
import { VIEWS, type View } from '@/components/collection/view';
import { InstancesPage, LOADERS } from '@/features/instances';
import { enumParam } from '@/lib/search-param';

interface InstancesSearch {
  view?: View;
  loader?: LoaderKind;
}

const viewParam = enumParam(VIEWS, 'grid');
const loaderParam = enumParam(LOADERS);

export const Route = createFileRoute('/instances/')({
  validateSearch: (search: Record<string, unknown>): InstancesSearch => ({
    view: viewParam(search.view),
    loader: loaderParam(search.loader),
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const { view = 'grid', loader } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <InstancesPage
      view={view}
      loader={loader}
      onViewChange={(next) =>
        navigate({
          search: (prev) => ({ ...prev, view: viewParam(next) }),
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
