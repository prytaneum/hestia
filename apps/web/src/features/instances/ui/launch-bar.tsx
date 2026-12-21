import { cn } from 'cn';

import type { InstanceStatus } from '@/api/instance';
import { formatPercent, formatProgress } from '@/lib/format';

import {
  isPreparing,
  type PreparingStatus,
  stageFill,
  stageLabel,
} from '../model/status';

export function LaunchBar({
  status,
  className,
}: {
  status: InstanceStatus | undefined;
  className?: string;
}) {
  if (!isPreparing(status)) return null;

  const fill = stageFill(status);
  const text = barText(status, fill);
  const face = (
    <span className="absolute inset-0 flex items-center px-4 tabular-nums">
      {text}
    </span>
  );

  return (
    <div
      role="progressbar"
      aria-label={stageLabel(status)}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={fill === null ? undefined : Math.floor(fill * 100)}
      aria-valuetext={text}
      className={cn(
        'h-9 overflow-hidden bg-card/90 text-xs font-semibold text-card-foreground',
        className,
      )}
    >
      {face}
      {fill === null ? (
        <span
          aria-hidden
          className="progress-sweep absolute bottom-0 left-0 h-1 bg-ember motion-reduce:w-full motion-reduce:animate-none"
        />
      ) : (
        <span
          aria-hidden
          className="absolute inset-0 bg-ember text-ember-foreground transition-[clip-path] duration-300 ease-linear motion-reduce:transition-none"
          style={{ clipPath: `inset(0 ${100 - fill * 100}% 0 0)` }}
        >
          {face}
        </span>
      )}
    </div>
  );
}

function barText(status: PreparingStatus, fill: number | null) {
  const label = stageLabel(status);
  if (fill === null) return label;
  if (status.state === 'java' || status.state === 'downloading') {
    return `${label} ${formatProgress(status.done, status.total)}`;
  }
  return `${label} ${formatPercent(fill)}`;
}
