import { PackCard } from '@/features/content';

import {
  usePack,
  usePackUpdate,
  useUnlinkPack,
  useUpdatePack,
} from '../queries/packs';

export function InstancePackCard({ id, busy }: { id: string; busy: boolean }) {
  const pack = usePack(id).data;
  const update = usePackUpdate(id, Boolean(pack?.versionId)).data;
  const apply = useUpdatePack(id);
  const unlink = useUnlinkPack(id);

  if (!pack) return null;

  return (
    <PackCard
      pack={pack}
      update={update ? { id: update.id, version: update.number } : null}
      busy={busy}
      onApply={apply.mutate}
      applying={apply.isPending}
      applyError={apply.error}
      unlink={unlink}
    />
  );
}
