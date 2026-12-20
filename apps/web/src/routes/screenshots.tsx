import { createFileRoute } from '@tanstack/react-router';

import {
  DEFAULT_GROUP_BY,
  type GroupBy,
  groupByParam,
  ScreenshotsPage,
} from '@/features/screenshots';

interface ScreenshotsSearch {
  group?: GroupBy;
}

export const Route = createFileRoute('/screenshots')({
  validateSearch: (search: Record<string, unknown>): ScreenshotsSearch => ({
    group: groupByParam(search.group),
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const { group = DEFAULT_GROUP_BY } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <ScreenshotsPage
      groupBy={group}
      onGroupByChange={(next) =>
        navigate({ search: { group: groupByParam(next) }, replace: true })
      }
    />
  );
}
