import { CompassIcon, PackageIcon } from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import { Skeleton } from '@/components/ui/skeleton';
import { ContentList } from '@/features/content';
import { m } from '@/paraglide/messages.js';

import { serverHost } from '../model/content-host';
import { reveal } from '../model/file-workspace';
import { isBusy } from '../model/status';
import { useCurseForgeKey, useServerFolders } from '../queries/content';
import { usePackPicker } from '../queries/pack-picker';
import { useRefreshProperties } from '../queries/properties';
import { useServerSoftware } from '../queries/software';
import type { ServerTabProps } from '../registry';
import { packStore, workspaceStore } from '../store';
import { PackBrowser } from './pack-browser';
import { RemoteOffline } from './remote-offline';

export function ServerContentTab({ server, remote }: ServerTabProps) {
  const software = useServerSoftware(server);
  const folders = useServerFolders(server);
  const key = useCurseForgeKey(remote).data;
  const navigate = useNavigate();
  const onWorldChange = useRefreshProperties(server);
  const packs = usePackPicker((pack) => packStore.actions.open(server, pack));

  if (remote.state !== 'connected') return <RemoteOffline remote={remote} />;
  if (software === undefined) return <Skeleton className="h-40" />;

  const showFile = (path: string) => {
    workspaceStore.actions.change(server, (workspace) =>
      reveal(workspace, path),
    );
    navigate({
      to: '/servers/$remote/$serverId',
      params: { remote: server.remote, serverId: server.id },
      search: { tab: 'files' },
    });
  };

  return (
    <>
      <ContentList
        host={serverHost(server, remote, software, key, {
          showFile,
          onWorldChange,
        })}
        folders={folders ?? []}
        locked={
          isBusy(server.status) ? m['app.servers.content.locked']() : undefined
        }
        addActions={[
          {
            id: 'browse-packs',
            label: m['app.content.browse_modpacks'](),
            icon: CompassIcon,
            onSelect: () => packs.setBrowsing(true),
          },
          {
            id: 'import-pack',
            label: m['app.content.pack.import'](),
            icon: PackageIcon,
            onSelect: packs.pickFile,
            disabled: packs.isPending,
          },
        ]}
      />
      <PackBrowser picker={packs} action={m['app.servers.pack.install']()} />
    </>
  );
}
