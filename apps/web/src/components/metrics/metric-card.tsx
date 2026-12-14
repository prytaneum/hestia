import type { ReactNode } from 'react';

export function MetricCard({
  label,
  detail,
  value,
  note,
  children,
}: {
  label: string;
  detail?: string;
  value: string;
  note?: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-col overflow-hidden border border-border">
      <div className="px-3 pt-2.5">
        <div className="flex items-baseline justify-between gap-3 text-[11px]">
          <span className="font-semibold tracking-wide text-muted-foreground uppercase">
            {label}
          </span>
          <span className="truncate text-muted-foreground tabular-nums">
            {detail}
          </span>
        </div>
        <div className="mt-1 flex items-baseline gap-2 tabular-nums">
          <span className="text-base font-semibold">{value}</span>
          {note && <span className="text-[11px] text-ember">{note}</span>}
        </div>
      </div>
      <div className="relative mt-2 min-h-24 flex-1">
        <div className="absolute inset-0">{children}</div>
      </div>
    </div>
  );
}
