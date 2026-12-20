import { useNavigate } from '@tanstack/react-router';

import type { ProgressUnit } from '@/lib/format';

import { isPreparing, stageLabel } from '../model/status';
import { useInstances } from './instances';
import { useInstanceStatuses } from './session';

export function useInstanceActivity() {
  const statuses = useInstanceStatuses();
  const instances = useInstances().data ?? [];
  const navigate = useNavigate();

  return instances.flatMap((instance) => {
    const status = statuses[instance.id];
    if (!isPreparing(status)) return [];
    const progress = 'done' in status ? status : undefined;
    const unit: ProgressUnit =
      status.state === 'processing' ? 'count' : 'bytes';
    return [
      {
        id: `instance:${instance.id}`,
        title: instance.name,
        detail: stageLabel(status),
        done: progress?.done ?? 0,
        total: progress?.total ?? 0,
        unit,
        open: () =>
          navigate({
            to: '/instances/$instanceId',
            params: { instanceId: instance.id },
          }),
      },
    ];
  });
}
