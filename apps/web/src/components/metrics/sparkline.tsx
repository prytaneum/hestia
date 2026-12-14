import { useId } from 'react';

export interface MetricPoint {
  time: number;
  value: number;
}

export function Sparkline({
  points,
  span,
  max,
  limit,
  hover,
  onHover,
}: {
  points: MetricPoint[];
  span: number;
  max: number;
  limit?: number;
  hover: number | null;
  onHover: (time: number | null) => void;
}) {
  const fillId = `sparkline-${useId().replace(/\W/g, '')}`;
  const end = points.at(-1)?.time ?? 0;
  const start = end - span;
  const x = (time: number) => ((time - start) / span) * 100;
  const y = (value: number) =>
    max > 0 ? 100 - (Math.min(value, max) / max) * 100 : 100;
  const line = points
    .map(({ time, value }, i) => `${i ? 'L' : 'M'}${x(time)},${y(value)}`)
    .join('');
  const active = hover === null ? undefined : nearest(points, hover);

  return (
    <div
      className="relative size-full"
      onPointerMove={(event) => {
        const rect = event.currentTarget.getBoundingClientRect();
        const time = start + ((event.clientX - rect.left) / rect.width) * span;
        onHover(nearest(points, time)?.time ?? null);
      }}
      onPointerLeave={() => onHover(null)}
    >
      <svg
        className="absolute inset-0 size-full overflow-visible"
        viewBox="0 0 100 100"
        preserveAspectRatio="none"
        aria-hidden
      >
        <defs>
          <linearGradient id={fillId} x1="0" y1="0" x2="0" y2="1">
            <stop
              offset="0"
              stopColor="var(--color-ember)"
              stopOpacity={0.28}
            />
            <stop offset="1" stopColor="var(--color-ember)" stopOpacity={0} />
          </linearGradient>
        </defs>
        {limit !== undefined && (
          <line
            x1={0}
            x2={100}
            y1={y(limit)}
            y2={y(limit)}
            className="stroke-muted-foreground/50"
            strokeDasharray="3 3"
            vectorEffect="non-scaling-stroke"
          />
        )}
        {points.length > 1 && (
          <>
            <path
              d={`${line}L${x(end)},100L${x(points[0].time)},100Z`}
              fill={`url(#${fillId})`}
            />
            <path
              d={line}
              fill="none"
              className="stroke-ember"
              strokeWidth={1.5}
              strokeLinejoin="round"
              vectorEffect="non-scaling-stroke"
            />
          </>
        )}
        {active && (
          <line
            x1={x(active.time)}
            x2={x(active.time)}
            y1={0}
            y2={100}
            className="stroke-foreground/30"
            vectorEffect="non-scaling-stroke"
          />
        )}
      </svg>
      {active && (
        <span
          className="pointer-events-none absolute size-1.5 -translate-1/2 rounded-full bg-ember ring-2 ring-background"
          style={{ left: `${x(active.time)}%`, top: `${y(active.value)}%` }}
        />
      )}
    </div>
  );
}

function nearest(points: MetricPoint[], time: number): MetricPoint | undefined {
  let best = points[0];
  for (const point of points) {
    if (Math.abs(point.time - time) < Math.abs(best.time - time)) best = point;
  }
  return best;
}
