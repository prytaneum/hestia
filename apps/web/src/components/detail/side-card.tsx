import { cn } from 'cn';
import type { ReactNode } from 'react';

export function SideCard({
  title,
  action,
  className,
  contentClassName,
  children,
}: {
  title: string;
  action?: ReactNode;
  className?: string;
  contentClassName?: string;
  children: ReactNode;
}) {
  return (
    <div className={cn('border border-border', className)}>
      <div className="flex items-center justify-between gap-3 border-b border-border px-3 py-2 text-xs text-muted-foreground">
        <span className="font-semibold tracking-wide uppercase">{title}</span>
        {action}
      </div>
      <div className={cn('p-3', contentClassName)}>{children}</div>
    </div>
  );
}
