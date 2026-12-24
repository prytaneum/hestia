import type { InstanceStatus } from '@/api/instance';
import { StageBar } from '@/components/stage/stage-bar';

import { isPreparing, stageFill, stageLabel } from '../model/status';

export function LaunchBar({
  status,
  className,
}: {
  status: InstanceStatus | undefined;
  className?: string;
}) {
  if (!isPreparing(status)) return null;

  return (
    <StageBar
      label={stageLabel(status)}
      fill={stageFill(status)}
      className={className}
    />
  );
}
