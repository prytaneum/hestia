import type { InstallStatus } from '@/api/java';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

export function InstallProgress({
  status,
  label,
}: {
  status: Extract<InstallStatus, { state: 'running' }>;
  label: string;
}) {
  const { done, total } = status;
  const percent = total > 0 ? Math.round((done / total) * 100) : 0;

  return (
    <div className="flex w-full flex-col gap-1.5">
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={total > 0 ? percent : undefined}
        className="h-1 overflow-hidden bg-muted"
      >
        {total > 0 ? (
          <div
            className="h-full bg-primary transition-[width] duration-200"
            style={{ width: `${percent}%` }}
          />
        ) : (
          <div className="h-full w-1/3 animate-pulse bg-primary/60" />
        )}
      </div>
      <div className="flex justify-between text-muted-foreground tabular-nums">
        <span>
          {total > 0
            ? m['app.settings.java.progress']({
                done: formatBytes(done),
                total: formatBytes(total),
              })
            : label}
        </span>
        {total > 0 && <span>{percent}%</span>}
      </div>
    </div>
  );
}
