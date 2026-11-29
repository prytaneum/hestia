import { PlugsIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { type CatalogueEntry, errorMessage, type PluginInfo } from '@/api';
import { ListingCard } from '@/components/listing-card';
import { Badge } from '@/components/ui/badge';
import { listingIcon } from '@/lib/remote-image';
import { m } from '@/paraglide/messages.js';
import { CardAction } from '../components';
import { usePluginIcon } from '../hooks';
import { InstallAction, useReleaseInstall } from './install';

export const listingImage = (entry: CatalogueEntry) =>
  entry.icon ? listingIcon(entry.repository, entry.id) : undefined;

export function CatalogueCard({
  entry,
  installed,
  offline,
}: {
  entry: CatalogueEntry;
  installed?: PluginInfo;
  offline: boolean;
}) {
  const install = useReleaseInstall(entry);
  const own = usePluginIcon(installed);

  return (
    <>
      <Link
        to="/plugins/catalogue/$repository/$id"
        params={{ repository: entry.repository, id: entry.id }}
        className="group block outline-none focus-visible:ring-1 focus-visible:ring-ring"
      >
        <ListingCard
          icon={PlugsIcon}
          image={own ?? listingImage(entry)}
          title={entry.name || entry.id}
          badges={
            installed && (
              <Badge variant="secondary">
                {m['plugin.manager.catalogue.installed']()}
              </Badge>
            )
          }
          description={entry.summary || entry.id}
          problem={install.error ? errorMessage(install.error) : undefined}
          meta={
            <>
              <span className="font-mono">{entry.version}</span>
              <span className="truncate">{entry.repository}</span>
            </>
          }
          action={
            <CardAction>
              <InstallAction
                entry={entry}
                installed={installed}
                install={install}
                offline={offline}
              />
            </CardAction>
          }
        />
      </Link>
      {install.review}
    </>
  );
}
