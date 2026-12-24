import { cn } from 'cn';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/badge';

export function StateBadge({
  failed = false,
  overlay = false,
  children,
}: {
  failed?: boolean;
  overlay?: boolean;
  children: ReactNode;
}) {
  return (
    <Badge
      variant={failed ? 'destructive' : 'secondary'}
      className={cn(
        'gap-1.5',
        overlay && 'bg-background/80 backdrop-blur-xs dark:bg-background/80',
      )}
    >
      {children}
    </Badge>
  );
}
