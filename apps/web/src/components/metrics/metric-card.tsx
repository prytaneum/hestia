import type { Icon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useRef } from 'react';

import { type MetricPoint, Sparkline } from './sparkline';

export function MetricCard({
  label,
  icon: Icon,
  value,
  detail,
  note,
  points,
  span,
  max,
  critical,
  muted,
  hover,
  onHover,
}: {
  label: string;
  icon: Icon;
  value: string;
  detail?: string;
  note?: string;
  points: MetricPoint[];
  span: number;
  max: number;
  critical?: boolean;
  muted?: boolean;
  hover: number | null;
  onHover: (time: number | null) => void;
}) {
  const plotRef = useRef<HTMLDivElement>(null);

  return (
    <div
      className="relative h-34 overflow-hidden border border-border"
      onPointerMove={(event) => {
        const plot = plotRef.current?.getBoundingClientRect();
        const end = points.at(-1)?.time;
        if (!plot || end === undefined) return;
        const ratio = (event.clientX - plot.left) / plot.width;
        onHover(nearest(points, end - span + ratio * span));
      }}
      onPointerLeave={() => onHover(null)}
    >
      <div className="px-4 pt-3.5">
        <div className="flex items-center gap-2 text-sm font-medium text-muted-foreground">
          {label}
          {note && (
            <span className="text-[11px] font-normal tabular-nums">{note}</span>
          )}
          <Icon className="ml-auto size-4.5" aria-hidden />
        </div>
        <div className="mt-0.5 flex items-baseline gap-1.5 whitespace-nowrap tabular-nums">
          <span
            className={cn(
              'text-3xl leading-9 font-bold tracking-tight',
              muted && 'text-muted-foreground',
            )}
          >
            {value}
          </span>
          {detail && (
            <span className="text-sm text-muted-foreground">{detail}</span>
          )}
        </div>
      </div>
      <div
        ref={plotRef}
        className="pointer-events-none absolute inset-x-0 bottom-0 h-15"
      >
        <Sparkline
          points={points}
          span={span}
          max={max}
          critical={critical}
          muted={muted}
          hover={hover}
        />
      </div>
    </div>
  );
}

function nearest(points: MetricPoint[], time: number): number {
  let best = points[0].time;
  for (const point of points) {
    if (Math.abs(point.time - time) < Math.abs(best - time)) best = point.time;
  }
  return best;
}
