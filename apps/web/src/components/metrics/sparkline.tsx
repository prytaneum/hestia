import { cn } from 'cn';
import { useId } from 'react';

export interface MetricPoint {
  time: number;
  value: number;
}

const BUCKET_MS = 6000;
const CURVE = 0.4;

export function Sparkline({
  points,
  span,
  max,
  critical = false,
  muted = false,
  hover,
}: {
  points: MetricPoint[];
  span: number;
  max: number;
  critical?: boolean;
  muted?: boolean;
  hover: number | null;
}) {
  const fillId = `sparkline-${useId().replace(/\W/g, '')}`;
  const start = (points.at(-1)?.time ?? 0) - span;
  const x = (time: number) => ((time - start) / span) * 100;
  const y = (value: number) =>
    max > 0 ? 100 - (Math.min(value, max) / max) * 100 : 100;
  const trend = smooth(points).map(({ time, value }) => ({
    x: x(time),
    y: y(value),
  }));
  const first = points.length > 0 ? x(points[0].time) : 100;
  const lead =
    first > (BUCKET_MS / span) * 100
      ? [
          { x: 0, y: 100 },
          { x: first, y: 100 },
        ]
      : [{ x: 0, y: trend[0].y }];
  const line = curve([...lead, ...trend]);

  return (
    <svg
      className={cn(
        'size-full overflow-visible',
        muted
          ? 'text-muted-foreground/60'
          : critical
            ? 'text-destructive'
            : 'text-ember',
      )}
      viewBox="0 0 100 100"
      preserveAspectRatio="none"
      aria-hidden
    >
      <defs>
        <linearGradient id={fillId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="currentColor" stopOpacity={0.22} />
          <stop offset="1" stopColor="currentColor" stopOpacity={0.02} />
        </linearGradient>
      </defs>
      <path d={`${line}L100,100L0,100Z`} fill={`url(#${fillId})`} />
      <path
        d={line}
        fill="none"
        stroke="currentColor"
        strokeWidth={2.5}
        strokeLinejoin="round"
        vectorEffect="non-scaling-stroke"
      />
      {hover !== null && (
        <line
          x1={x(hover)}
          x2={x(hover)}
          y1={0}
          y2={100}
          className="stroke-foreground/40"
          vectorEffect="non-scaling-stroke"
        />
      )}
    </svg>
  );
}

function smooth(points: MetricPoint[]): MetricPoint[] {
  const buckets = new Map<number, MetricPoint[]>();
  for (const point of points) {
    const key = Math.floor(point.time / BUCKET_MS);
    const bucket = buckets.get(key);
    if (bucket) bucket.push(point);
    else buckets.set(key, [point]);
  }
  return [...buckets.values()].map((bucket) => ({
    time: bucket[bucket.length - 1].time,
    value: bucket.reduce((sum, { value }) => sum + value, 0) / bucket.length,
  }));
}

function curve(points: { x: number; y: number }[]): string {
  return points
    .map((point, i) => {
      if (i === 0) return `M${point.x},${point.y}`;
      const from = points[i - 1];
      const bend = (point.x - from.x) * CURVE;
      return `C${from.x + bend},${from.y} ${point.x - bend},${point.y} ${point.x},${point.y}`;
    })
    .join('');
}
