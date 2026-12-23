import { PackCard } from '@/features/content';

import { isBusy } from '../model/status';
import {
  useApplyServerPack,
  useServerPack,
  useServerPackUpdate,
  useUnlinkServerPack,
} from '../queries/pack';
import type { ServerTabProps } from '../registry';

export function ServerPackCard({ server, remote }: ServerTabProps) {
  const online = remote.state === 'connected';
  const pack = useServerPack(server).data;
  const update = useServerPackUpdate(
    server,
    online && Boolean(pack?.link),
  ).data;
  const apply = useApplyServerPack(server);
  const unlink = useUnlinkServerPack(server);

  if (!pack) return null;

  return (
    <PackCard
      pack={{
        ...pack,
        iconUrl: pack.link?.iconUrl ?? null,
        versionId: pack.link?.versionId ?? null,
      }}
      update={update ? { id: update.versionId, version: update.version } : null}
      busy={!online || isBusy(server.status)}
      apply={apply}
      unlink={unlink}
    />
  );
}
