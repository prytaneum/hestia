import { PuzzlePieceIcon } from '@phosphor-icons/react';

import { EmptyState } from '@/components/empty-state';
import { Skeleton } from '@/components/ui/skeleton';
import { ContentList } from '@/features/content';
import { linkLabel } from '@/features/daemon';
import { m } from '@/paraglide/messages.js';

import { serverHost } from '../model/content-host';
import { isBusy } from '../model/status';
import { useCurseForgeKey, useServerFolders } from '../queries/content';
import { useServerSoftware } from '../queries/software';
import type { ServerTabProps } from '../registry';

export function ServerContentTab({ server, remote }: ServerTabProps) {
  const software = useServerSoftware(server);
  const folders = useServerFolders(server);
  const key = useCurseForgeKey(remote).data;

  if (software === null || folders?.length === 0) {
    return (
      <EmptyState
        className="h-full"
        icon={<PuzzlePieceIcon />}
        description={m['app.servers.content.unsupported']()}
      />
    );
  }
  if (!software || !folders) return <Skeleton className="h-40" />;

  return (
    <ContentList
      host={serverHost(server, remote, software, key)}
      folders={folders}
      locked={
        remote.state !== 'connected'
          ? linkLabel(remote)
          : isBusy(server.status)
            ? m['app.servers.content.locked']()
            : undefined
      }
    />
  );
}
