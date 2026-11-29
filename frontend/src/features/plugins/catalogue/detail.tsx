import { PlugsIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { type CatalogueEntry, errorMessage, type PluginInfo } from '@/api';
import { DetailHero } from '@/components/detail-hero';
import { Empty } from '@/components/empty';
import { Bone } from '@/components/skeleton';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';
import { pluginCatalogueQueries, pluginQueries } from '@/queries/plugin';
import {
  AboutLayout,
  Facts,
  Fingerprint,
  PluginFault,
  Readme,
} from '../components';
import { usePluginIcon } from '../hooks';
import { listingImage } from './card';
import { InstallAction, useReleaseInstall } from './install';

export function ListingDetailPage({
  repository,
  id,
}: {
  repository: string;
  id: string;
}) {
  const browse = useQuery(pluginCatalogueQueries.browse());
  const installed = useQuery(pluginQueries.list()).data?.find(
    (plugin) => plugin.id === id,
  );
  const entry = browse.data?.entries.find(
    (candidate) => candidate.repository === repository && candidate.id === id,
  );

  if (browse.isPending) {
    return (
      <div className="space-y-4 p-6">
        <Bone className="h-8 w-64" />
        <Bone className="h-40" />
      </div>
    );
  }
  if (!entry) {
    return (
      <div className="p-6">
        <Empty
          icon={WarningCircleIcon}
          description={browse.error ? errorMessage(browse.error) : undefined}
        >
          {m['plugin.manager.catalogue.missing']()}
        </Empty>
      </div>
    );
  }
  return <ListingDetail entry={entry} installed={installed} />;
}

function ListingDetail({
  entry,
  installed,
}: {
  entry: CatalogueEntry;
  installed?: PluginInfo;
}) {
  const offline = useOffline();
  const install = useReleaseInstall(entry);
  const own = usePluginIcon(installed);
  const readme = useQuery({
    ...pluginCatalogueQueries.readme(entry.repository, entry.id),
    enabled: entry.readme,
  });

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        parentLabel={m['plugin.manager.tabs.catalogue']()}
        parentTo="/plugins/catalogue"
        icon={PlugsIcon}
        iconUrl={own ?? listingImage(entry)}
        name={entry.name || entry.id}
        badges={
          <>
            <Badge variant="outline" className="font-mono">
              {entry.version}
            </Badge>
            {installed && (
              <Badge variant="secondary">
                {m['plugin.manager.catalogue.installed']()}
              </Badge>
            )}
          </>
        }
        actions={
          <InstallAction
            entry={entry}
            installed={installed}
            install={install}
            offline={offline}
            size="default"
          />
        }
      />
      <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-5">
        <PluginFault error={install.error ?? readme.error} />
        <AboutLayout
          main={
            <Readme
              text={readme.data?.text}
              pending={entry.readme && readme.isPending}
              summary={entry.summary}
            />
          }
          aside={
            <Facts
              rows={[
                [
                  m['plugin.manager.detail.id'](),
                  <span key="id" className="font-mono">
                    {entry.id}
                  </span>,
                ],
                [
                  m['plugin.manager.detail.version'](),
                  <span key="version" className="font-mono">
                    {entry.version}
                  </span>,
                ],
                [m['plugin.manager.detail.repository'](), entry.repository],
                [
                  m['plugin.manager.detail.author'](),
                  <Fingerprint key="author" value={entry.author} />,
                ],
              ]}
            />
          }
        />
      </div>
      {install.review}
    </div>
  );
}
