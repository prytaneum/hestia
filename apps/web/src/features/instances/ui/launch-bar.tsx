import type { InstanceStatus } from '@/api/instance';
import { StageBar } from '@/components/stage/stage-bar';
import { formatPercent } from '@/lib/format';

import { isPreparing, stageFill, stageLabel } from '../model/status';

export function LaunchBar({
  status,
  className,
}: {
  status: InstanceStatus | undefined;
  className?: string;
}) {
  if (!isPreparing(status)) return null;
  const label = stageLabel(status);
  const fill = stageFill(status);

  return (
    <StageBar
      label={label}
      text={fill === null ? label : `${label} ${formatPercent(fill)}`}
      fill={fill}
      className={className}
    />
  );
}
