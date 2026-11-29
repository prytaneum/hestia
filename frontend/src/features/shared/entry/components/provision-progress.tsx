import { useEffect, useRef, useState } from 'react';

import type { ProvisionPhase, ProvisionProgress } from '@/api';
import {
  Progress,
  ProgressLabel,
  ProgressValue,
} from '@/components/ui/progress';
import { bytes, bytesPerSecond, RateMeter } from '@/lib/format';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';

const BYTE_PHASES: ProvisionPhase[] = ['java', 'server', 'client', 'content'];
const COUNT_PHASES: ProvisionPhase[] = [
  'libraries',
  'assets',
  'backup',
  'overrides',
  'archive',
  'extract',
];

export function phaseLabel(phase: ProvisionPhase): string {
  switch (phase) {
    case 'resolving':
      return m['domain.phase.resolving_profile']();
    case 'backup':
      return m['domain.phase.backing_up']();
    case 'java':
      return m['domain.phase.installing_java']();
    case 'server':
      return m['domain.phase.downloading_server']();
    case 'client':
    case 'libraries':
    case 'assets':
      return m['domain.phase.downloading']({ name: phase });
    case 'content':
      return m['domain.phase.mirroring']();
    case 'overrides':
      return m['domain.phase.writing_pack_files']();
    case 'archive':
      return m['domain.phase.archiving']();
    case 'extract':
      return m['domain.phase.extracting']();
    default:
      return phase;
  }
}

export function overallRatio(p: ProvisionProgress): number {
  const unit = p.total > 0 ? Math.min(1, p.current / p.total) : 0;
  if (p.items && p.items > 0) {
    return Math.min(1, ((p.item ?? 1) - 1 + unit) / p.items);
  }
  return unit;
}

export function isMeasurable(p: ProvisionProgress): boolean {
  return p.total > 0 || (p.items ?? 0) > 0;
}

function detailLine(p: ProvisionProgress, rate: number): string {
  const parts: string[] = [];
  if (p.items && p.items > 0) parts.push(`${p.item ?? 0}/${p.items}`);
  if (BYTE_PHASES.includes(p.phase)) {
    if (p.detail) parts.push(p.detail);
    const total = p.total > 0 ? bytes(p.total) : '?';
    parts.push(`${bytes(p.current)} / ${total}`);
    if (rate > 0) parts.push(bytesPerSecond(rate));
  } else if (COUNT_PHASES.includes(p.phase) && p.total > 0) {
    parts.push(`${p.current} / ${p.total}`);
  } else if (p.detail) {
    parts.push(p.detail);
  }
  return parts.join(' · ');
}

function useRate(progress: ProvisionProgress | null): number {
  const meter = useRef(new RateMeter());
  const phase = useRef<ProvisionPhase | null>(null);
  const [rate, setRate] = useState(0);
  useEffect(() => {
    if (!progress) {
      meter.current.reset();
      phase.current = null;
      setRate(0);
      return;
    }
    if (progress.phase !== phase.current) {
      meter.current.reset();
      phase.current = progress.phase;
    }
    setRate(meter.current.observe(progress.current));
  }, [progress]);
  return rate;
}

export function ProvisionProgressView({
  progress,
  indeterminate = false,
  fallbackLabel,
  compact = false,
  className,
}: {
  progress: ProvisionProgress | null;
  indeterminate?: boolean;
  fallbackLabel?: string;
  compact?: boolean;
  className?: string;
}) {
  const measurable =
    !indeterminate && progress !== null && isMeasurable(progress);
  const rate = useRate(measurable ? progress : null);
  const label = progress
    ? phaseLabel(progress.phase)
    : (fallbackLabel ?? m['domain.phase.resolving_profile']());

  if (!measurable) {
    return (
      <div
        className={cn(
          'flex flex-col justify-center',
          compact ? 'gap-1' : 'gap-2',
          className,
        )}
      >
        <span className="text-xs">{label}</span>
        <div className="relative h-1 w-full overflow-hidden bg-muted">
          <div className="progress-sweep absolute inset-y-0 left-0 bg-primary" />
        </div>
        {progress?.detail && (
          <p className="truncate text-xs text-muted-foreground">
            {progress.detail}
          </p>
        )}
      </div>
    );
  }

  const detail = progress ? detailLine(progress, rate) : '';
  return (
    <div
      className={cn(
        'flex flex-col justify-center',
        compact ? 'gap-1' : 'gap-2',
        className,
      )}
    >
      <Progress value={progress ? Math.round(overallRatio(progress) * 100) : 0}>
        <ProgressLabel>{label}</ProgressLabel>
        <ProgressValue />
      </Progress>
      {detail && (
        <p className="text-xs text-muted-foreground tabular-nums">{detail}</p>
      )}
    </div>
  );
}
