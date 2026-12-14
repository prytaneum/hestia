import { formatProgress } from '@/lib/format';

export function TransferProgress({
  done,
  total,
  label,
}: {
  done: number;
  total: number;
  label: string;
}) {
  const known = total > 0;
  const percent = known ? Math.round((done / total) * 100) : 0;

  return (
    <div className="flex w-full flex-col gap-1.5">
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={known ? percent : undefined}
        className="h-1 overflow-hidden bg-muted"
      >
        {known ? (
          <div
            className="h-full bg-primary transition-[width] duration-200"
            style={{ width: `${percent}%` }}
          />
        ) : (
          <div className="h-full w-1/3 animate-pulse bg-primary/60" />
        )}
      </div>
      <div className="flex justify-between text-muted-foreground tabular-nums">
        <span>{known ? formatProgress(done, total) : label}</span>
        {known && <span>{percent}%</span>}
      </div>
    </div>
  );
}
