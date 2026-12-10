import { PlugsIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { DetailHero } from '@/components/layout/detail-hero';
import { Empty } from '@/components/layout/empty';
import { Bone } from '@/components/layout/skeleton';
import { m } from '@/paraglide/messages.js';
import { pluginQueries, usePluginNamer } from '@/queries/plugin';
import { PageBody, PluginOff } from '../components';
import { useContributions, usePluginIcon } from '../hooks';

export function ContributedPage({
  plugin,
  page,
}: {
  plugin: string;
  page: string;
}) {
  const { data: list, isPending } = useQuery(pluginQueries.list());
  const { pages } = useContributions();
  const nameOf = usePluginNamer();
  const icon = usePluginIcon(
    list?.find((candidate) => candidate.id === plugin),
  );
  const found = pages.find(
    (candidate) =>
      candidate.slot === 'nav' &&
      !candidate.nav &&
      candidate.plugin === plugin &&
      candidate.id === page,
  );

  if (isPending) return <Bone className="m-6 h-40" />;
  const owner = list?.find((candidate) => candidate.id === plugin);
  if (!found && owner?.state === 'disabled') {
    return <PluginOff plugin={plugin} className="h-full" />;
  }
  if (!found) {
    return (
      <Empty className="h-full" icon={WarningCircleIcon}>
        {m['plugin.page.missing']()}
      </Empty>
    );
  }

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        parentLabel={nameOf(plugin)}
        parentTo="/plugins/installed/$id"
        parentParams={{ id: plugin }}
        icon={PlugsIcon}
        iconUrl={icon}
        name={found.title}
        badges={null}
        actions={null}
      />
      <div className="min-h-0 flex-1 overflow-y-auto">
        <PageBody page={found} />
      </div>
    </div>
  );
}
