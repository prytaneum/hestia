import { PlugsIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { type CatalogueEntry, errorMessage, type PluginInfo } from '@/api';
import { ListingCard, listingLink } from '@/components/display/listing-card';
import { Badge } from '@/components/ui/badge';
import { listingIcon } from '@/lib/remote-image';
import { m } from '@/paraglide/messages.js';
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

  const title = entry.name || entry.id;

  return (
    <>
      <ListingCard
        icon={PlugsIcon}
        image={own ?? listingImage(entry)}
        title={title}
        link={
          <Link
            to="/plugins/catalogue/$repository/$id"
            params={{ repository: entry.repository, id: entry.id }}
            aria-label={title}
            className={listingLink}
          />
        }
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
          <InstallAction
            entry={entry}
            installed={installed}
            install={install}
            offline={offline}
          />
        }
      />
      {install.review}
    </>
  );
}
