import { cn } from 'cn';

const BOX = { sm: 'h-7 w-44', md: 'h-8 w-56' } as const;

export function StageProgress({
  label,
  fill,
  detail,
  size,
}: {
  label: string;
  fill: number | null;
  detail?: string;
  size: keyof typeof BOX;
}) {
  const percent = fill === null ? null : Math.floor(fill * 100);
  const face = (
    <span className="flex min-w-0 items-baseline gap-1 px-2.5">
      <span className="truncate">{label}</span>
      {percent !== null && (
        <span className="shrink-0 tabular-nums">{percent}%</span>
      )}
    </span>
  );

  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent ?? undefined}
      aria-valuetext={percent === null ? label : `${label} ${percent}%`}
      aria-busy={percent === null || undefined}
      title={detail}
      className={cn(
        'relative flex items-center overflow-hidden border border-border bg-muted text-xs font-medium',
        BOX[size],
      )}
    >
      {face}
      {fill !== null ? (
        <div
          aria-hidden
          className="absolute inset-0 flex items-center bg-ember text-ember-foreground transition-[clip-path] duration-300 ease-linear motion-reduce:transition-none"
          style={{ clipPath: `inset(0 ${100 - fill * 100}% 0 0)` }}
        >
          {face}
        </div>
      ) : (
        <div
          aria-hidden
          className="absolute inset-x-0 bottom-0 h-0.5 animate-pulse bg-ember"
        />
      )}
    </div>
  );
}
