import { useNavigate } from '@tanstack/react-router';

import { Skeleton } from '@/components/ui/skeleton';
import { ContentList } from '@/features/content';
import { m } from '@/paraglide/messages.js';

import { serverHost } from '../model/content-host';
import { reveal } from '../model/file-workspace';
import { isBusy } from '../model/status';
import { useCurseForgeKey, useServerFolders } from '../queries/content';
import { useRefreshProperties } from '../queries/properties';
import { useServerSoftware } from '../queries/software';
import type { ServerTabProps } from '../registry';
import { workspaceStore } from '../store';
import { RemoteOffline } from './remote-offline';

export function ServerContentTab({ server, remote }: ServerTabProps) {
  const software = useServerSoftware(server);
  const folders = useServerFolders(server);
  const key = useCurseForgeKey(remote).data;
  const navigate = useNavigate();
  const onWorldChange = useRefreshProperties(server);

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
    <ContentList
      host={serverHost(server, remote, software, key, {
        showFile,
        onWorldChange,
      })}
      folders={folders ?? []}
      locked={
        isBusy(server.status) ? m['app.servers.content.locked']() : undefined
      }
    />
  );
}
