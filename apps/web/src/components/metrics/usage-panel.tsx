import { useState } from 'react';

import type { Usage } from '@/api/core/usage';
import { StatusDot } from '@/components/status-dot';
import {
  formatBytes,
  formatMinutes,
  formatPercent,
  formatTime,
} from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { MetricCard } from './metric-card';
import { Sparkline } from './sparkline';

const MEMORY_HEADROOM = 1.1;
const MINUTE_MS = 60_000;

const cpuLabel = (cpu: number) => formatPercent(cpu / 100);

export function UsagePanel({
  samples,
  span,
  memoryLimit,
  live,
}: {
  samples: Usage[];
  span: number;
  memoryLimit?: number;
  live: boolean;
}) {
  const [hover, setHover] = useState<number | null>(null);
  const current =
    samples.find((sample) => sample.time === hover) ?? samples.at(-1);
  const cpu = samples.map(({ time, cpu }) => ({ time, value: cpu }));
  const memory = samples.map(({ time, memory }) => ({ time, value: memory }));
  const cpuPeak = Math.max(0, ...cpu.map(({ value }) => value));
  const memoryPeak = Math.max(0, ...memory.map(({ value }) => value));
  const note = hover === null ? undefined : formatTime(hover);
  const measured = samples.length > 0;

  return (
    <section className="flex flex-1 flex-col gap-2">
      <header className="flex items-center justify-between gap-3 text-[11px] text-muted-foreground">
        <h2 className="font-semibold tracking-wide uppercase">
          {m['app.usage.title']()}
        </h2>
        <span className="flex items-center gap-1.5">
          <StatusDot tone={live ? 'on' : 'off'} className="size-1.5" />
          {live
            ? m['app.usage.live']({ duration: formatMinutes(span / MINUTE_MS) })
            : m['app.usage.idle']()}
        </span>
      </header>
      <div className="grid flex-1 gap-3 sm:grid-cols-2">
        <MetricCard
          label={m['app.usage.cpu']()}
          detail={
            measured
              ? m['app.usage.peak']({ value: cpuLabel(cpuPeak) })
              : undefined
          }
          value={current ? cpuLabel(current.cpu) : '—'}
          note={note}
        >
          <Sparkline
            points={cpu}
            span={span}
            max={100}
            hover={hover}
            onHover={setHover}
          />
        </MetricCard>
        <MetricCard
          label={m['app.usage.memory']()}
          detail={
            memoryLimit !== undefined
              ? m['app.usage.allocated']({ size: formatBytes(memoryLimit) })
              : measured
                ? m['app.usage.peak']({ value: formatBytes(memoryPeak) })
                : undefined
          }
          value={current ? formatBytes(current.memory) : '—'}
          note={note}
        >
          <Sparkline
            points={memory}
            span={span}
            max={Math.max(memoryLimit ?? 0, memoryPeak) * MEMORY_HEADROOM}
            limit={memoryLimit}
            hover={hover}
            onHover={setHover}
          />
        </MetricCard>
      </div>
    </section>
  );
}
