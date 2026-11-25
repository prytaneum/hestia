import { PlugsIcon } from '@phosphor-icons/react';
import { useIsMutating, useMutation } from '@tanstack/react-query';
import { useState } from 'react';
import type { CatalogueEntry, Inspection, PluginInfo } from '@/api';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { Thumbnail } from '@/components/ui/thumbnail';
import { listingIcon } from '@/lib/remote-image';
import { m } from '@/paraglide/messages.js';
import { keys } from '@/queries';
import { pluginMutations } from '@/queries/plugin';
import { Fingerprint, PluginFault } from '../components';
import { usePluginIcon } from '../hooks';
import { GrantReview } from '../review';

function InstalledThumbnail({
  plugin,
  fallback,
}: {
  plugin: PluginInfo;
  fallback?: string;
}) {
  return (
    <Thumbnail
      src={usePluginIcon(plugin)}
      fallback={fallback}
      icon={PlugsIcon}
      size="xl"
    />
  );
}

export function CatalogueRow({
  entry,
  installed,
  offline,
}: {
  entry: CatalogueEntry;
  installed?: PluginInfo;
  offline: boolean;
}) {
  const inspect = useMutation({
    ...pluginMutations.inspectRelease(),
    meta: { notify: false },
  });
  const install = useMutation({
    ...pluginMutations.installRelease(),
    meta: { notify: false },
  });
  const installing =
    useIsMutating({ mutationKey: keys.plugins.installMutations }) > 0;
  const [found, setFound] = useState<Inspection>();
  const name = entry.name || entry.id;
  const release = { repository: entry.repository, id: entry.id };
  const icon = entry.icon ? listingIcon(entry.repository, entry.id) : undefined;

  const close = () => {
    setFound(undefined);
    install.reset();
  };

  return (
    <li className="flex items-center gap-4 px-4 py-3">
      {installed ? (
        <InstalledThumbnail plugin={installed} fallback={icon} />
      ) : (
        <Thumbnail src={icon} icon={PlugsIcon} size="xl" />
      )}
      <div className="min-w-0 flex-1 space-y-0.5">
        <div className="flex min-w-0 items-center gap-2">
          <p className="truncate text-sm font-medium">{name}</p>
          <span className="shrink-0 text-muted-foreground">·</span>
          <code className="shrink-0 text-xs text-muted-foreground">
            {entry.repository}
          </code>
          <Fingerprint value={entry.author} />
        </div>
        {entry.summary && (
          <p className="truncate text-xs text-muted-foreground">
            {entry.summary}
          </p>
        )}
        <p className="truncate font-mono text-xs text-muted-foreground">
          {entry.id}
        </p>
        <PluginFault error={inspect.error} />
      </div>
      <Badge variant="outline" className="font-mono">
        {entry.version}
      </Badge>
      {installed ? (
        <Badge variant="secondary">
          {m['plugin.manager.catalogue.installed']()}
        </Badge>
      ) : (
        <Button
          size="sm"
          disabled={installing || offline}
          aria-label={m['plugin.manager.catalogue.install.label']({ name })}
          onClick={() => inspect.mutate(release, { onSuccess: setFound })}
        >
          {inspect.isPending ? (
            <Spinner />
          ) : (
            m['plugin.manager.catalogue.install.action']()
          )}
        </Button>
      )}
      {found && (
        <GrantReview
          inspection={found}
          listingName={entry.name}
          pending={install.isPending}
          error={install.error}
          onClose={close}
          onInstall={(choice) =>
            install.mutate(
              {
                release: { ...release, version: found.version },
                approvalDigest: found.approvalDigest,
                choice,
              },
              { onSuccess: close },
            )
          }
        />
      )}
    </li>
  );
}
