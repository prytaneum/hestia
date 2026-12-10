import { ArrowRightIcon, PlusIcon } from '@phosphor-icons/react';
import { useIsMutating, useMutation } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useState } from 'react';
import type { CatalogueEntry, Inspection, PluginInfo } from '@/api';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { keys } from '@/queries/keys';
import { pluginMutations } from '@/queries/plugin';
import { GrantReview } from '../review';

export function useReleaseInstall(entry: CatalogueEntry) {
  const inspect = useMutation({
    ...pluginMutations.inspectRelease(),
    meta: { notify: false },
  });
  const install = useMutation({
    ...pluginMutations.installRelease(),
    meta: { notify: false },
  });
  const busy =
    useIsMutating({ mutationKey: keys.plugins.installMutations }) > 0;
  const [found, setFound] = useState<Inspection>();
  const release = { repository: entry.repository, id: entry.id };

  const close = () => {
    setFound(undefined);
    install.reset();
  };

  return {
    start: () => inspect.mutate(release, { onSuccess: setFound }),
    inspecting: inspect.isPending,
    busy,
    error: inspect.error,
    review: found && (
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
    ),
  };
}

export function InstallAction({
  entry,
  installed,
  install,
  offline,
  size = 'xs',
}: {
  entry: CatalogueEntry;
  installed?: PluginInfo;
  install: ReturnType<typeof useReleaseInstall>;
  offline: boolean;
  size?: 'xs' | 'default';
}) {
  const navigate = useNavigate();
  const name = entry.name || entry.id;

  if (installed) {
    return (
      <Button
        size={size}
        variant="outline"
        data-icon="inline-end"
        onClick={() =>
          navigate({
            to: '/plugins/installed/$id',
            params: { id: installed.id },
          })
        }
      >
        {m['plugin.manager.catalogue.manage']()}
        <ArrowRightIcon />
      </Button>
    );
  }

  return (
    <Button
      size={size}
      variant={size === 'xs' ? 'outline' : 'default'}
      data-icon="inline-start"
      className={
        size === 'xs'
          ? undefined
          : 'bg-ember text-ember-foreground hover:bg-ember/90'
      }
      disabled={install.busy || offline}
      aria-label={m['plugin.manager.catalogue.install.label']({ name })}
      onClick={install.start}
    >
      {install.inspecting ? <Spinner /> : <PlusIcon weight="bold" />}
      {m['plugin.manager.catalogue.install.action']()}
    </Button>
  );
}
