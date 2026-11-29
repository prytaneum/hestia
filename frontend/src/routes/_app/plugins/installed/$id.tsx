import { createFileRoute } from '@tanstack/react-router';
import { PluginDetailPage, type PluginTab } from '@/features/plugins';

const TABS: PluginTab[] = ['permissions', 'commands'];

export const Route = createFileRoute('/_app/plugins/installed/$id')({
  validateSearch: (search: Record<string, unknown>): { tab?: PluginTab } => ({
    tab: TABS.find((tab) => tab === search.tab),
  }),
  component: RouteComponent,
});

function RouteComponent() {
  const { id } = Route.useParams();
  const { tab = 'overview' } = Route.useSearch();
  const navigate = Route.useNavigate();
  return (
    <PluginDetailPage
      id={id}
      tab={tab}
      onTabChange={(next) =>
        navigate({
          search: next === 'overview' ? {} : { tab: next },
          replace: true,
        })
      }
    />
  );
}
