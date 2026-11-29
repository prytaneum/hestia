import type { ReactNode } from 'react';
import { useEffect, useRef, useState } from 'react';
import { Area, AreaChart, YAxis } from 'recharts';

import type { DiskBreakdown } from '@/api/types';
import {
  Card,
  CardAction,
  CardContent,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import { type ChartConfig, ChartContainer } from '@/components/ui/chart';
import { StatusDot } from '@/components/ui/status-dot';
import { bytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

const DECAY = 0.6;
const DECAY_MS = 450;

interface Sample {
  cpu: number;
  mem: number;
}

function useResourceSeries(running: boolean, live: Sample[]): Sample[] {
  const [decay, setDecay] = useState<Sample[]>([]);
  const lastLive = useRef<Sample[]>(live);
  if (running && live.length > 0) lastLive.current = live;

  useEffect(() => {
    if (running) {
      setDecay([]);
      return;
    }
    if (lastLive.current.length === 0) return;
    setDecay(lastLive.current);
    const id = setInterval(() => {
      setDecay((prev) => {
        let anyNonZero = false;
        const next = prev.map((s) => {
          const cpu = s.cpu * DECAY < 0.3 ? 0 : s.cpu * DECAY;
          const mem = s.mem * DECAY < 0.5 ? 0 : s.mem * DECAY;
          if (cpu > 0 || mem > 0) anyNonZero = true;
          return { cpu, mem };
        });
        if (!anyNonZero) clearInterval(id);
        return next;
      });
    }, DECAY_MS);
    return () => clearInterval(id);
  }, [running]);

  return running ? live : decay;
}

const chartConfig = () =>
  ({
    cpu: { label: m['app.label.cpu'](), color: 'var(--color-ember)' },
    mem: { label: m['app.label.memory'](), color: 'var(--chart-2)' },
  }) satisfies ChartConfig;

function Sparkline({
  data,
  dataKey,
  color,
  max,
}: {
  data: Sample[];
  dataKey: 'cpu' | 'mem';
  color: string;
  max: number;
}) {
  return (
    <ChartContainer
      config={chartConfig()}
      className="aspect-auto h-full w-full"
    >
      <AreaChart data={data} margin={{ top: 4, right: 0, bottom: 0, left: 0 }}>
        <defs>
          <linearGradient id={`fill-${dataKey}`} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor={color} stopOpacity={0.35} />
            <stop offset="100%" stopColor={color} stopOpacity={0.04} />
          </linearGradient>
        </defs>
        <YAxis domain={[0, max]} hide />
        <Area
          dataKey={dataKey}
          type="monotone"
          stroke={color}
          strokeWidth={1.5}
          fill={`url(#fill-${dataKey})`}
          isAnimationActive={false}
          dot={false}
        />
      </AreaChart>
    </ChartContainer>
  );
}

function MetricCard({
  label,
  value,
  children,
}: {
  label: string;
  value: ReactNode;
  children: ReactNode;
}) {
  return (
    <Card className="gap-3">
      <CardHeader>
        <CardTitle className="text-xs font-medium tracking-wide text-muted-foreground uppercase">
          {label}
        </CardTitle>
        <CardAction className="self-center font-heading text-xl font-semibold tabular-nums">
          {value}
        </CardAction>
      </CardHeader>
      <CardContent className="min-h-24 flex-1">{children}</CardContent>
    </Card>
  );
}

function DiskStrip({
  diskBytes,
  breakdown,
}: {
  diskBytes: number;
  breakdown?: DiskBreakdown;
}) {
  const parts = breakdown ? diskParts(diskBytes, breakdown) : [];
  return (
    <div className="flex flex-col gap-2 bg-card px-4 py-3 ring-1 ring-foreground/10">
      <div className="flex items-baseline justify-between text-xs">
        <span className="tracking-wide text-muted-foreground uppercase">
          {m['app.label.disk']()}
        </span>
        <span className="tabular-nums">{bytes(diskBytes)}</span>
      </div>
      <div className="flex h-1.5 w-full overflow-hidden">
        {parts.map((p) => (
          <div
            key={p.id}
            style={{
              width: `${diskBytes ? (p.size / diskBytes) * 100 : 0}%`,
              background: p.color,
            }}
          />
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-x-5 gap-y-1 text-[11px] text-muted-foreground">
        {parts.map((p) => (
          <span key={p.id} className="flex items-center gap-1.5">
            <span className="size-2" style={{ background: p.color }} />
            {p.label()}
            <span className="tabular-nums text-foreground">
              {bytes(p.size)}
            </span>
          </span>
        ))}
      </div>
    </div>
  );
}

function diskParts(
  total: number,
  { worldsBytes, contentBytes, backupsBytes }: DiskBreakdown,
) {
  return [
    {
      id: 'worlds',
      label: m['app.label.worlds'],
      size: worldsBytes,
      color: 'var(--color-ember)',
    },
    {
      id: 'content',
      label: m['app.label.content'],
      size: contentBytes,
      color: 'var(--chart-2)',
    },
    {
      id: 'backups',
      label: m['app.label.backups'],
      size: backupsBytes,
      color: 'var(--chart-3)',
    },
    {
      id: 'other',
      label: m['app.label.other'],
      size: total - worldsBytes - contentBytes - backupsBytes,
      color: 'var(--chart-4)',
    },
  ];
}

export interface LiveResources {
  running: boolean;
  memoryLimitGb: number;
  diskBytes: number;
  diskBreakdown?: DiskBreakdown;
  series: Sample[];
}

export function ResourceCards({ live }: { live: LiveResources }) {
  const running = live.running;
  const series = useResourceSeries(running, live.series);

  const limitGb = live.memoryLimitGb;
  const diskBytes = live.diskBytes;
  const now = series[series.length - 1] ?? { cpu: 0, mem: 0 };

  return (
    <div className="flex flex-1 flex-col gap-3">
      <div className="flex items-center gap-2">
        <span className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {m['app.label.system_resources']()}
        </span>
        <span className="flex items-center gap-1.5 text-[11px] text-muted-foreground">
          <StatusDot tone={running ? 'on' : 'off'} />
          {running ? m['app.status.live']() : m['app.status.idle']()}
        </span>
      </div>

      <div className="grid flex-1 gap-3 sm:grid-cols-2">
        <MetricCard
          label={m['app.label.cpu']()}
          value={running ? `${Math.round(now.cpu)}%` : '—'}
        >
          <Sparkline
            data={series}
            dataKey="cpu"
            color="var(--color-ember)"
            max={100}
          />
        </MetricCard>

        <MetricCard
          label={m['app.label.memory']()}
          value={
            running ? (
              <>
                {(now.mem / 1024).toFixed(1)}
                <span className="ml-1 text-xs font-normal text-muted-foreground">
                  / {limitGb} GB
                </span>
              </>
            ) : (
              '—'
            )
          }
        >
          <Sparkline
            data={series}
            dataKey="mem"
            color="var(--chart-2)"
            max={limitGb * 1024}
          />
        </MetricCard>
      </div>

      <DiskStrip diskBytes={diskBytes} breakdown={live.diskBreakdown} />
    </div>
  );
}
