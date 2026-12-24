import { PackCard } from '@/features/content';

import { projectPack } from '../model/pack';
import { isBusy } from '../model/status';
import {
  useServerPack,
  useServerPackUpdate,
  useUnlinkServerPack,
} from '../queries/pack';
import type { ServerTabProps } from '../registry';
import { packStore } from '../store';

export function ServerPackCard({ server, remote }: ServerTabProps) {
  const online = remote.state === 'connected';
  const pack = useServerPack(server).data;
  const update = useServerPackUpdate(
    server,
    online && Boolean(pack?.link),
  ).data;
  const unlink = useUnlinkServerPack(server);

  if (!pack) return null;

  const { link } = pack;
  const review = (versionId: string) => {
    if (!link) return;
    const release = update ?? {
      versionId,
      version: pack.version,
      loaders: [],
      gameVersions: [],
      serverPackSize: null,
    };
    const project = {
      provider: link.provider,
      id: link.projectId,
      title: pack.name,
    };
    packStore.actions.open(server, projectPack(project, release));
  };

  return (
    <PackCard
      pack={{
        ...pack,
        iconUrl: link?.iconUrl ?? null,
        versionId: link?.versionId ?? null,
      }}
      update={update ? { id: update.versionId, version: update.version } : null}
      busy={!online || isBusy(server.status)}
      onApply={review}
      unlink={unlink}
    />
  );
}
