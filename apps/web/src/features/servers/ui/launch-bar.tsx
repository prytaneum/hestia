import type { ServerStatus } from '@/api/server';
import { StageBar } from '@/components/stage/stage-bar';

import { isPreparing, stageFill, stageLabel } from '../model/status';

export function LaunchBar({
  status,
  className,
}: {
  status: ServerStatus;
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
