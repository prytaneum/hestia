import { CpuIcon, MemoryIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { Usage } from '@/api/core/usage';
import { formatBytes, formatPercent, formatTime } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { MetricCard } from './metric-card';

const GIB = 1024 ** 3;
const MINUTE_MS = 60_000;
const CPU_MAX = 100;
const CPU_CRITICAL = 90;
const MEMORY_HEADROOM = 1.1;

const lastPlayed = (minutes: string) => m['app.usage.last_played']({ minutes });

export function UsagePanel({
  samples,
  span,
  memoryLimit,
  live,
  endedNote,
}: {
  samples: Usage[];
  span: number;
  memoryLimit?: number;
  live: boolean;
  endedNote?: (minutes: string) => string;
}) {
  const [hover, setHover] = useState<number | null>(null);
  const hovered = samples.find((sample) => sample.time === hover);
  const ended = !live && samples.length > 0;
  const peak = {
    cpu: Math.max(0, ...samples.map(({ cpu }) => cpu)),
    memory: Math.max(0, ...samples.map(({ memory }) => memory)),
  };
  const shown = hovered ?? (live ? samples.at(-1) : peak);
  const cpu = shown?.cpu ?? 0;
  const memory = shown?.memory ?? 0;
  const peakLabel = ended && !hovered ? m['app.usage.peak']() : undefined;

  const shared = {
    span,
    muted: !live,
    note: hovered
      ? formatTime(hovered.time)
      : ended
        ? (endedNote ?? lastPlayed)(String(span / MINUTE_MS))
        : undefined,
    hover: hovered?.time ?? null,
    onHover: setHover,
  };

  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <MetricCard
        {...shared}
        label={m['app.usage.cpu']()}
        icon={CpuIcon}
        value={formatPercent(cpu / 100)}
        detail={peakLabel}
        points={samples.map((sample) => ({
          time: sample.time,
          value: sample.cpu,
        }))}
        max={CPU_MAX}
        critical={live && cpu >= CPU_CRITICAL}
      />
      <MetricCard
        {...shared}
        label={m['app.usage.memory']()}
        icon={MemoryIcon}
        value={formatBytes(memory, memory || GIB)}
        detail={peakLabel}
        points={samples.map((sample) => ({
          time: sample.time,
          value: sample.memory,
        }))}
        max={Math.max(memoryLimit ?? 0, peak.memory * MEMORY_HEADROOM)}
      />
    </div>
  );
}
